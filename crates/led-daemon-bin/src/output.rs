//! GS4.1 — a camada de saída do daemon: **uma abstração, três protocolos**.
//!
//! ## O que muda no daemon quando o protocolo muda: **nada**
//!
//! O daemon fala com [`OutputManager::send`] e mais nada. DDP, Art-Net e sACN são escolhidos
//! por **configuração** ([`OutputConfig`]), e a diferença entre eles morre aqui dentro. Trocar
//! `--output ddp://…` por `--output artnet://…` não toca uma linha de `run.rs`.
//!
//! ## Nenhuma segunda implementação
//!
//! Este módulo **não** serializa pacotes. DDP reusa `led_player::DdpOutput`, Art-Net e sACN
//! reusam `led_protocols::{ArtNetDevice, SacnDevice}` por trás do `Hal` — o mesmo caminho que
//! o `led-player` já validou em hardware real (94/94 frames, 2026-07-20). Um segundo
//! serializador seria uma segunda coisa para divergir.
//!
//! ## "Nenhum frame perdido por erro interno"
//!
//! Um erro de envio é **contado e devolvido**, nunca engolido. E não derruba o laço: a regra
//! de degradação segura do `control-protocol.md` diz que o show continua. A distinção que
//! importa é entre *falhar em silêncio* (proibido) e *falhar, registar e prosseguir*
//! (correto) — [`OutputStats`] existe para que a diferença seja observável.

use led_core::{ColorFormat, CompiledLayout, LogicalFrame, OutputError, ProtocolOutput, RgbOrder};
use led_hal::{CalibrationLut, Hal, SaidaAutorizada};
use led_hardware_profile::{
    Calibration as ProfileCalibration, HardwareProfile, Protocol, Transport,
};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};

/// Porta padrão de cada protocolo, para o caso de a configuração não a dar.
pub const DDP_PORT: u16 = 4048;
pub const ARTNET_PORT: u16 = 6454;
pub const SACN_PORT: u16 = 5568;

/// Os três protocolos de saída.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputProtocol {
    /// Pixel-nativo, 487 px/datagrama — ~3× menos pacotes que Art-Net para o mesmo rig.
    /// **É o caminho validado em hardware** (WLED, 2026-07-20).
    Ddp,
    /// ArtDmx unicast, 170 px/universo. Também **validado em hardware** (2026-07-23).
    ArtNet,
    /// E1.31 unicast. ⚠️ **Bloqueado no rig atual por firmware**, não por nós: o WLED 16.0.1
    /// não faz bind do receiver na porta 5568 (investigado byte-a-byte em 2026-07-23; um
    /// sender de referência independente falha igual). O código está correto e testado; o
    /// que falta é do outro lado.
    Sacn,
}

impl OutputProtocol {
    /// **A faixa de universos deste protocolo** (ADR-0029 §7.1). `None` = não endereça por
    /// universo.
    ///
    /// # A sintaxe é comum; a semântica não é
    ///
    /// `IP@N` escreve-se igual nos dois protocolos que usam universos, e isso **não** implica
    /// a mesma faixa. Os valores abaixo estão lidos do código deste repositório, não da
    /// memória de ninguém:
    ///
    /// - **Art-Net** — `artnet.rs` compõe o port-address como `SubUni | (Net << 8) & 0x7F`,
    ///   ou seja **15 bits**: `0..=32767`, e o **zero é válido** (foi ele que a bancada de
    ///   2026-07-23 confirmou alinhado com o `dmx.uni` do WLED).
    /// - **sACN (E1.31)** — `packet.rs` diz, em comentário e em vector de teste,
    ///   *"universe field round-trips 1..=63999"*, começando em **1**. O **zero não é um
    ///   universo E1.31**; e `device.rs::multicast_addr(0)` daria `239.255.0.0`, que não é
    ///   um grupo válido.
    ///
    /// # Uma fonte, não duas
    ///
    /// [`OutputProtocol::usa_universos`] **deriva** daqui. Um booleano ao lado desta faixa
    /// seriam duas verdades sobre a mesma coisa, e a segunda apodreceria em silêncio — é a
    /// regra que o GS4.3 aplicou à fragmentação, aplicada aos universos.
    pub fn faixa_de_universos(self) -> Option<(u16, u16)> {
        match self {
            OutputProtocol::Ddp => None,
            OutputProtocol::ArtNet => Some((0, 32_767)),
            OutputProtocol::Sacn => Some((1, 63_999)),
        }
    }

    /// **Este protocolo endereça por universo?** Derivado de [`Self::faixa_de_universos`].
    ///
    /// É o que decide se `@UNIVERSO` é obrigatório ou proibido no `--output`. O DDP endereça
    /// por **byte** (`pixel_offset`), logo um universo escrito ao lado dele não teria efeito
    /// nenhum — e aceitá-lo em silêncio confirmaria uma crença errada do operador.
    pub fn usa_universos(self) -> bool {
        self.faixa_de_universos().is_some()
    }
}

impl OutputProtocol {
    /// **Todos os protocolos que o `OutputManager` sabe construir** (ADR-0024).
    ///
    /// Existe para que o `Available{}` passado ao validador não possa divergir do `match` de
    /// [`OutputManager::open`] — que é exaustivo por construção. Um protocolo novo sem entrada
    /// aqui faria o daemon **recusar profiles que sabe construir**; há um teste que obriga
    /// esta lista a cobrir todas as variantes.
    pub const ALL: [OutputProtocol; 3] =
        [OutputProtocol::Ddp, OutputProtocol::ArtNet, OutputProtocol::Sacn];

    pub fn as_str(self) -> &'static str {
        match self {
            OutputProtocol::Ddp => "ddp",
            OutputProtocol::ArtNet => "artnet",
            OutputProtocol::Sacn => "sacn",
        }
    }
    pub fn default_port(self) -> u16 {
        match self {
            OutputProtocol::Ddp => DDP_PORT,
            OutputProtocol::ArtNet => ARTNET_PORT,
            OutputProtocol::Sacn => SACN_PORT,
        }
    }
    /// O protocolo declarado pelo `HardwareProfile`. **Uma só tradução, num só sítio.**
    pub fn from_profile(p: Protocol) -> Self {
        match p {
            Protocol::Ddp => OutputProtocol::Ddp,
            Protocol::ArtNet => OutputProtocol::ArtNet,
            Protocol::Sacn => OutputProtocol::Sacn,
        }
    }
    /// A tradução inversa, para reusar as derivações do profile.
    pub fn to_profile(self) -> Protocol {
        match self {
            OutputProtocol::Ddp => Protocol::Ddp,
            OutputProtocol::ArtNet => Protocol::ArtNet,
            OutputProtocol::Sacn => Protocol::Sacn,
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "ddp" => Some(OutputProtocol::Ddp),
            "artnet" | "art-net" => Some(OutputProtocol::ArtNet),
            "sacn" | "e131" => Some(OutputProtocol::Sacn),
            _ => None,
        }
    }
}

/// **Um nó físico**: onde está, e que fatia do show lhe pertence (ADR-0029).
///
/// É tudo — e só — o que é da **instância**. O ADR-0018 já tinha traçado esta linha ao
/// manter `address` e `first_universe` fora do `HardwareProfile`: o profile descreve um
/// *tipo* de hardware, e cinco nós do mesmo tipo diferem exactamente nestes campos.
///
/// Por isso a `Calibration` **não** está aqui: ela é do profile, e cinco nós do mesmo preset
/// partilham-na por construção. Pô-la neste struct sugeriria que pode divergir por nó — e
/// então o ADR-0019 teria de ser revisitado. Não tem, porque não pode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alvo {
    pub addr: SocketAddr,
    /// Só Art-Net/sACN. O DDP endereça por byte e ignora universos.
    pub first_universe: u16,
    /// Onde começa a fatia deste nó **no show**, em pixels.
    ///
    /// **Derivado, nunca declarado** — o operador dá endereços, e a repartição sai do
    /// `max_pixels` do profile. É a mesma disciplina do `pixels_per_datagram`, que deriva do
    /// MTU em vez de viver escrito ao lado dele: a mesma verdade em dois sítios apodrece no
    /// segundo (GS4.3).
    ///
    /// Com um alvo é sempre `0`, e foi isso que escondeu o TD-016 até agora.
    pub pixel_offset: u32,
    /// Quantos pixels **deste** nó. A soma dos alvos é o show; nenhum deles é o show.
    pub pixel_count: usize,
    /// **Escape do blackout** (ADR-0017 decisão 7) — requisito normativo, não recomendação.
    ///
    /// Vive aqui, no `Alvo`, e **não** no `HardwareProfile`, porque é da **instância**: dois
    /// nós do mesmo modelo podem ter estatutos diferentes no palco. É a mesma fronteira que o
    /// ADR-0029 traça, e o contraste com a `Calibration` — que **não** está aqui, precisamente
    /// por ser do *tipo* — é o que torna a distinção verificável em vez de convencional.
    ///
    /// Razão física, do ADR: **um traje de dança autónomo não pode ser apagado por um botão de
    /// consola**, e um blackout que o operador julga total mas não é constitui falsa sensação
    /// de segurança. O escape existe para que essa diferença seja **declarada**, em vez de
    /// descoberta no palco.
    ///
    /// Por omissão é `false`: um nó só escapa se **alguém o declarar**, nunca por acidente.
    pub escapa_blackout: bool,
}

/// Reparte `total` píxeis por `n` nós, cada um com `max_por_no` no máximo.
///
/// Devolve `(pixel_offset, pixel_count)` por nó, **por ordem dos endereços**. É a mesma
/// disciplina do `pixels_per_datagram`: **derivado**, nunca declarado ao lado da verdade de
/// onde sai (GS4.3 — *"a mesma verdade duas vezes, e a segunda apodrece em silêncio"*).
///
/// # Porque o resto fica no ÚLTIMO nó e não distribuído
///
/// Encher cada nó até ao `max_pixels` e deixar o resto no último é o que torna a repartição
/// **função só do profile e da ordem** — acrescentar um endereço no fim não mexe nas fatias
/// dos anteriores. Distribuir o resto por igual faria a fatia do robô 1 mudar quando alguém
/// ligasse o robô 6, e o operador teria de reconfigurar o rig inteiro para acrescentar um nó.
///
/// # Um nó sem píxeis é recusado, não aceite em silêncio
///
/// Cinco endereços para um show que cabe em dois significa que o operador está enganado
/// sobre uma das duas coisas. Abrir sockets que nunca enviam nada esconderia isso até
/// alguém reparar no palco.
///
/// # O que esta função NÃO decide: `first_universe`
///
/// Todos os alvos recebem o **mesmo** `first_universe`. Isto assume o modelo *"cada
/// controlador tem o seu próprio espaço de universos"*, que é como o WLED se comporta por
/// omissão (`dmx.uni:0`) e o que a validação de hardware de 2026-07-23 observou num nó. O
/// par que identifica um destino passa a ser **(IP, universo)**, e dois nós podem usar o
/// universo 1 sem colidir porque o unicast os separa.
///
/// **Não está verificado com dois nós físicos.** O projecto xLights do operador usa a
/// convenção oposta (universos 1–149 contíguos pelos cinco robôs), e se o rig real exigir
/// essa, a derivação passa a ser `first_universe + i × universos_por_nó` — mudança de uma
/// linha aqui, e é o critério de reversão desta decisão.
///
/// # Um CHAMADOR, não uma segunda implementação (ADR-0030 §6, fatia C2a)
///
/// A aritmética vive em `led_hardware_profile::repartir` e tem **um só dono**. Esta função
/// escolhe a política do nó ([`UnidadeVazia::Recusa`]) e traduz o erro para o vocabulário do
/// daemon — *«endereço de saída»*, *«nó»*, *«max_pixels»* — que é do daemon e não da regra.
/// Reescrever o laço aqui seria a segunda implementação que o §6 existe para impedir.
fn repartir(total: usize, max_por_no: usize, n: usize) -> Result<Vec<(u32, usize)>, String> {
    use led_hardware_profile::{RepartirError, UnidadeVazia};

    match led_hardware_profile::repartir(total, max_por_no, n, UnidadeVazia::Recusa) {
        Ok(fatias) => Ok(fatias.into_iter().map(|f| (f.pixel_offset, f.pixel_count)).collect()),
        Err(RepartirError::SemUnidades) => {
            Err("é preciso pelo menos um endereço de saída".into())
        }
        Err(RepartirError::TectoZero) => {
            // O validador do ADR-0018 já emite `ZeroLimit`, e o ADR-0024 impede a saída de
            // abrir. Aqui é uma guarda contra divisão por zero, não uma segunda política.
            Err("o profile declara max_pixels = 0".into())
        }
        Err(RepartirError::NaoCabe { total, tecto, unidades, capacidade }) => Err(format!(
            "o show tem {total} px e os {unidades} nó(s) declaram no máximo {tecto} px cada \
             ({capacidade} no total)"
        )),
        Err(RepartirError::UnidadeSemPixeis { indice, total, tecto, unidades, cabem_em }) => {
            Err(format!(
                "o nó {indice} ficaria sem píxeis: {total} px cabem em {cabem_em} nó(s) de \
                 {tecto}, e foram dados {unidades} endereços"
            ))
        }
        Err(e @ RepartirError::UniversoForaDeFaixa { .. }) => {
            // Inalcançável por este caminho: a repartição por NÓ não deriva universos (a
            // fronteira do §4-bis é da porta). Traduzido em vez de `unreachable!` — um
            // pânico no caminho de saída seria pior que uma recusa.
            Err(format!("repartição recusada: {e:?}"))
        }
    }
}

/// Como a saída é construída. **É isto que o daemon recebe**; ele nunca vê um driver.
///
/// Sem `Eq`: a calibração é `f32`, e igualdade total sobre vírgula flutuante não existe.
/// `PartialEq` chega para os testes compararem duas configurações.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputConfig {
    pub protocol: OutputProtocol,
    /// Os nós, por ordem. **Nunca vazio** — uma saída sem alvo não é uma saída.
    pub alvos: Vec<Alvo>,
    /// Os pixels do **show**, não de um nó. É a soma das fatias.
    pub pixel_count: usize,
    /// Formato e **ordem de canais** do nó. Vem do `HardwareProfile` quando há um.
    ///
    /// ⚠️ Antes do GS4.3 isto era `RgbOrder::Rgb` **fixo no código** — o que estava errado
    /// para o rig real, cujos WLED são **GRB**. Um nó GRB alimentado com bytes RGB acende
    /// vermelho onde devia acender verde. O profile já declarava a ordem certa desde o
    /// ADR-0018; faltava alguém consultá-la.
    pub color: ColorFormat,
    /// Pixels por universo **declarados pelo nó**.
    pub pixels_per_universe: u16,
    /// Saídas físicas do nó (ADR-0030 §5). Como todo o resto aqui, é uma **primitiva
    /// derivada** do profile — o descritor compila e desaparece (ADR-0018 decisão 7).
    pub ports: u16,
    /// Tecto de píxeis **do nó**, declarado pelo profile. A capacidade por porta deriva
    /// daqui (§4); não é o tamanho do show, que é o `pixel_count`.
    pub max_pixels: u32,
    /// MTU e heartbeat declarados. **A fragmentação deriva daqui** — não é um segundo número.
    pub transport: Transport,
    /// Correção óptica declarada pelo nó (ADR-0019 Emenda 1). **Vem do profile**, como tudo
    /// o resto que é físico — não há aqui um segundo `Calibration`.
    pub calibration: ProfileCalibration,
    /// O nó **declara** responder a descoberta (ArtPoll). Quando é `false`, sondá-lo e
    /// concluir "ausente" seria punir o nó por se comportar como declarou.
    pub supports_discovery: bool,
}

impl OutputConfig {
    /// Resolve a configuração da saída: **tudo o que é físico vem do [`HardwareProfile`]**.
    ///
    /// `spec` é o **endereço da instância** — `host[:porta]` ou `proto://host[:porta]`. É a
    /// única coisa que a CLI ainda diz sobre a saída, porque é a única que **não** é do tipo
    /// de hardware: o ADR-0018 já tinha decidido que `Identity` não tem endereço.
    ///
    /// # O esquema, quando escrito, é conferido — não é uma segunda fonte
    ///
    /// `ddp://…` continua a ser aceite, mas apenas se **concordar** com o protocolo que o
    /// profile declara; discordar é erro, não é uma escolha. Assim o operador pode continuar a
    /// escrever o que já escrevia sem que exista um segundo sítio de onde o protocolo possa
    /// vir. O profile manda; o esquema, quando existe, é uma afirmação a verificar.
    ///
    /// # A porta não é configuração física
    ///
    /// 4048/6454/5568 são **identidade dos protocolos** (IANA/spec), não propriedades deste
    /// nó — mudam quando o protocolo muda, e o protocolo vem do profile. Por isso vivem em
    /// [`OutputProtocol::default_port`] e não no `HardwareProfile`.
    pub fn resolve(
        profile: &HardwareProfile,
        spec: &str,
        pixel_count: usize,
    ) -> Result<Self, String> {
        Self::resolve_muitos(profile, std::slice::from_ref(&spec.to_string()), pixel_count)
    }

    /// Os endereços dos alvos, por ordem — o que a prova de rede (TD-040) tem de cobrir.
    pub fn enderecos(&self) -> Vec<SocketAddr> {
        self.alvos.iter().map(|a| a.addr).collect()
    }

    /// Resolve **N** especificações de endereço. `resolve` delega aqui com uma lista de um.
    ///
    /// A ordem dos endereços **é** a ordem das fatias (ADR-0029 §2): o primeiro `--output`
    /// recebe o início do show. Por isso a lista não é ordenada nem deduplicada em silêncio —
    /// reordenar mudaria que pixels vão para que robô.
    /// **Sem parâmetro de universo**: ele vem de cada `spec` (ADR-0029 §7). Era aqui que o
    /// `1` implícito do `stage.rs` entrava — e a bancada de 2026-07-23 diz que era o valor
    /// errado para o nó validado.
    pub fn resolve_muitos(
        profile: &HardwareProfile,
        specs: &[String],
        pixel_count: usize,
    ) -> Result<Self, String> {
        let protocol = OutputProtocol::from_profile(profile.capabilities.protocol);
        let mut alvos = Vec::with_capacity(specs.len());
        for spec in specs {
            alvos.push(Self::um_endereco(spec, protocol, profile)?);
        }
        Self::from_profile_muitos(profile, &alvos, pixel_count)
    }

    /// Uma especificação → `(endereço, universo)`, com o esquema conferido contra o profile.
    ///
    /// Aceita `IP[:PORTA][@UNIVERSO]` e `proto://IP[:PORTA][@UNIVERSO]`. IPv6 **entre
    /// colchetes** (`[::1]:6454@0`) — sem eles não há como distinguir os `:` do endereço do
    /// separador de porta, e adivinhar seria a classe de omissão que o §7 proíbe.
    ///
    /// **Não há universo por omissão** (ADR-0029 §7): ausente num protocolo que os usa é
    /// erro, presente num que não os usa é erro.
    fn um_endereco(
        spec: &str,
        protocol: OutputProtocol,
        profile: &HardwareProfile,
    ) -> Result<(SocketAddr, u16), String> {
        let (esquema, resto) = match spec.split_once("://") {
            Some((e, r)) => (Some(e), r),
            None => (None, spec),
        };
        if let Some(e) = esquema {
            let escrito = OutputProtocol::parse(e)
                .ok_or_else(|| format!("protocolo desconhecido `{e}` (ddp|artnet|sacn)"))?;
            if escrito != protocol {
                return Err(format!(
                    "`{e}://` contradiz o profile `{}`, que declara {}. \
                     O protocolo vem do HardwareProfile — corrija o esquema ou o preset",
                    profile.identity.model,
                    protocol.as_str()
                ));
            }
        }

        // O universo, se escrito. `rsplit_once` porque `@` não ocorre em endereços IP nem em
        // IPv6 — o último é inequivocamente o separador.
        let (endereco, universo) = match resto.rsplit_once('@') {
            Some((e, u)) => {
                let n = u.parse::<u16>().map_err(|_| {
                    format!("universo inválido `{u}` em `{spec}` (use um inteiro 0..65535)")
                })?;
                (e, Some(n))
            }
            None => (resto, None),
        };

        // Porta: em IPv6 entre colchetes ela vem depois de `]:`; fora deles, qualquer `:`.
        let tem_porta = if endereco.starts_with('[') {
            endereco.rsplit_once("]:").is_some()
        } else {
            endereco.contains(':')
        };
        let com_porta = if tem_porta {
            endereco.to_string()
        } else {
            format!("{endereco}:{}", protocol.default_port())
        };
        let addr: SocketAddr = com_porta.parse().map_err(|_| {
            format!("endereço inválido `{com_porta}` (use IP[:porta], IPv6 entre colchetes)")
        })?;

        // ── A regra do §7: recusar, nunca adivinhar ──────────────────────────
        match (protocol.faixa_de_universos(), universo) {
            // **Fora da faixa é recusa, não truncatura.** O `build_art_dmx` mascara um
            // universo acima de 32767 em silêncio (40000 → 7232); esta fronteira apanha-o
            // antes de lá chegar. A correcção na origem é fatia própria (ADR-0029 §7.1).
            (Some((min, max)), Some(u)) if u < min || u > max => Err(format!(
                "`{spec}`: universo {u} fora da faixa do {} ({min}..={max}). \
                 A sintaxe é comum aos protocolos, a faixa não é",
                protocol.as_str()
            )),
            (Some(_), Some(u)) => Ok((addr, u)),
            (Some(_), None) => Err(format!(
                "`{spec}`: o preset `{}` usa {} e exige o universo — escreva `{endereco}@N`. \
                 Não há omissão: a bancada de 2026-07-23 mostrou que o universo errado \
                 desloca a fita sem erro nenhum",
                profile.identity.model,
                protocol.as_str()
            )),
            (None, None) => Ok((addr, 0)),
            (None, Some(_)) => Err(format!(
                "`{spec}`: o {} endereça por byte e ignora universos — remova o `@`",
                protocol.as_str()
            )),
        }
    }

    /// Constrói a saída a partir de um [`HardwareProfile`]. **É o único construtor** —
    /// [`OutputConfig::resolve`] delega aqui depois de resolver o endereço.
    ///
    /// # Não existe caminho sem profile
    ///
    /// Até ao GS4.3 havia um `parse` que preenchia cor e universos com omissões (`RgbOrder::Rgb`
    /// e 170). Essas omissões **estavam erradas** para o rig real, cujos WLED são GRB, e um
    /// valor errado por omissão é pior que a ausência de valor: parece configuração. Foram
    /// removidas, e com elas a possibilidade de o daemon adivinhar o hardware.
    ///
    /// O endereço e o primeiro universo **não** saem do profile: são da *instância*, não do
    /// tipo de hardware — é a separação que o ADR-0018 fixou quando decidiu que `Identity`
    /// não tem endereço.
    pub fn from_profile(
        profile: &HardwareProfile,
        addr: SocketAddr,
        pixel_count: usize,
        first_universe: u16,
    ) -> Result<Self, String> {
        Self::from_profile_muitos(profile, &[(addr, first_universe)], pixel_count)
    }

    /// O construtor de **N nós** — e o único que constrói de facto.
    ///
    /// [`OutputConfig::from_profile`] delega aqui com uma lista de um. Não há um caminho para
    /// um nó e outro para N: o que muda é o comprimento da lista (ADR-0029 §1). Um segundo
    /// construtor seria a assimetria que este ADR existe para impedir — e é exactamente a
    /// classe do defeito de 2026-08-07f (*"pior que a ausência uniforme, porque pareceria
    /// feito"*).
    ///
    /// **Todos os alvos partilham o mesmo `profile`**, e isso é uma regra, não uma omissão:
    /// a `Calibration` é do tipo de hardware, logo cinco nós do mesmo preset partilham a LUT
    /// por construção (ADR-0029 §3). Um rig de perfis mistos é recusado por não ser
    /// exprimível aqui, em vez de ser silenciosamente mal calibrado.
    pub fn from_profile_muitos(
        profile: &HardwareProfile,
        alvos_base: &[(SocketAddr, u16)],
        pixel_count: usize,
    ) -> Result<Self, String> {
        let addrs: Vec<SocketAddr> = alvos_base.iter().map(|(a, _)| *a).collect();
        if addrs.is_empty() {
            return Err("é preciso pelo menos um endereço de saída".into());
        }
        // Dois nós no mesmo endereço receberiam fatias diferentes e o controlador veria os
        // dois fluxos — o último a chegar ganha, e o palco pisca. É erro do operador, e é
        // barato de apanhar aqui.
        for (i, a) in addrs.iter().enumerate() {
            if let Some(j) = addrs[..i].iter().position(|b| b == a) {
                return Err(format!(
                    "o endereço {a} aparece duas vezes (posições {j} e {i}); \
                     dois alvos no mesmo nó sobrepõem-se no fio"
                ));
            }
        }
        // ── ADR-0024: validação ESTÁTICA, antes de existir saída ──────────────
        //
        // Corre aqui porque o laço já chama esta construção **antes** do pré-voo e do `Arm`:
        // um profile com erro devolve `Err`, o palco não abre, e o daemon termina em
        // `NeverStarted`. Assim um profile inválido **nunca chega a `Ready`** sem que o
        // `PreflightReport` (congelado na GS1.6) precise de um quarto campo.
        //
        // `Warning` **não** recusa: o preset RGBW-sobre-DDP avisa por desenho, e bloqueá-lo
        // mudaria o significado de `Warning` fixado no ADR-0018. O aviso vai para o journal
        // pelo chamador (`abrir_palco`), que é quem tem o journal.
        let disponiveis = Self::drivers_disponiveis();
        let v = led_hardware_profile::validate(
            profile,
            &led_hardware_profile::Available {
                interfaces: &disponiveis.0,
                protocols: &disponiveis.1,
            },
        );
        if v.has_errors() {
            let quais: Vec<String> = v.errors().map(|f| format!("{f:?}")).collect();
            return Err(format!(
                "profile `{}` invalido (ADR-0024): {}",
                profile.identity.model,
                quais.join("; ")
            ));
        }

        if pixel_count == 0 {
            return Err("pixel_count tem de ser > 0".into());
        }
        if !profile.transport.heartbeat_is_safe() {
            return Err(format!(
                "heartbeat declarado de {} ms nao respeita o teto de {} ms do LUMYX_GOSL",
                profile.transport.heartbeat_ms,
                Transport::MAX_GAP_MS
            ));
        }

        // A repartição é **derivada** do `max_pixels` e da ordem dos endereços (ADR-0029 §2).
        // Com um alvo, dá exactamente `offset 0, count = show inteiro` — que é o
        // comportamento anterior, sem ramo próprio.
        let fatias = repartir(pixel_count, profile.limits.max_pixels as usize, addrs.len())
            .map_err(|e| format!("{e} (nó `{}`)", profile.identity.model))?;

        let alvos = alvos_base
            .iter()
            .zip(fatias)
            .map(|((addr, first_universe), (pixel_offset, pixel_count))| Alvo {
                addr: *addr,
                // **Declarado por alvo** (ADR-0029 §7). Deixou de haver um valor global: as
                // duas convenções — mesmo universo em todos (WLED) ou contíguos (xLights) —
                // são exprimíveis, e o daemon não escolhe por ninguém.
                first_universe: *first_universe,
                pixel_offset,
                pixel_count,
                escapa_blackout: false,
            })
            .collect();

        Ok(Self {
            protocol: OutputProtocol::from_profile(profile.capabilities.protocol),
            alvos,
            pixel_count,
            color: profile.capabilities.color,
            pixels_per_universe: profile.limits.pixels_per_universe,
            ports: profile.capabilities.ports,
            max_pixels: profile.limits.max_pixels,
            transport: profile.transport,
            calibration: profile.calibration,
            supports_discovery: profile.capabilities.supports_discovery,
        })
    }

    /// O que o `OutputManager` **sabe construir hoje** — a lista que o validador recebe como
    /// dado (ADR-0018 mantém o crate leaf; ADR-0024 fixa que é o `OutputManager` quem a dá).
    ///
    /// `Ethernet` e `WiFi` têm driver: as duas são UDP sobre IP e o daemon fala com ambas. O
    /// bloqueio do ADR-0005 é do `WifiBlockGuard`, contra a interface **do host**, no pré-voo
    /// — pô-lo aqui seria duplicar o enforcement no sítio errado. `Spi`/`Pwm` não têm driver.
    fn drivers_disponiveis() -> ([led_hardware_profile::OutputInterface; 2], [Protocol; 3]) {
        use led_hardware_profile::OutputInterface;
        let protocolos = [
            OutputProtocol::ALL[0].to_profile(),
            OutputProtocol::ALL[1].to_profile(),
            OutputProtocol::ALL[2].to_profile(),
        ];
        ([OutputInterface::Ethernet, OutputInterface::WiFi], protocolos)
    }

    /// Os avisos do validador, para o chamador os registar. Vazio quando não há.
    pub fn avisos_do_profile(profile: &HardwareProfile) -> Vec<String> {
        let d = Self::drivers_disponiveis();
        led_hardware_profile::validate(
            profile,
            &led_hardware_profile::Available { interfaces: &d.0, protocols: &d.1 },
        )
        .warnings()
        .map(|f| format!("{f:?}"))
        .collect()
    }

    /// O **primeiro** alvo. Para os caminhos que ainda só sabem falar com um nó.
    ///
    /// Não é um atalho permanente: existe para que a separação tipo/instância possa entrar
    /// sem reescrever tudo de uma vez. Um caminho que use isto **não** é multi-controlador.
    pub fn primeiro(&self) -> &Alvo {
        self.alvos.first().expect("uma saida tem sempre pelo menos um alvo")
    }

    /// **Todos os alvos são loopback?** (ADR-0029 §6)
    ///
    /// `all`, e não `any`. A excepção do ADR-0005 vale porque um datagrama de loopback não
    /// atravessa interface nenhuma — e basta **um** alvo de rede para haver fio a proteger.
    /// Um `any` desligaria o gate do WiFi para o rig inteiro por causa dos nós que não
    /// contam, que é exactamente a mutação que o controlo negativo
    /// `num_alvo_de_rede_o_wifi_ativo_reprova_mesmo` já apanhou uma vez.
    pub fn todos_loopback(&self) -> bool {
        self.alvos.iter().all(|a| a.addr.ip().is_loopback())
    }

    /// A ordem de canais, seja qual for o formato.
    /// O layout físico da fatia deste nó, **pedido ao dono** (ADR-0030 §8).
    ///
    /// # Porque isto não constrói o mapa aqui
    ///
    /// Até ao C2b o daemon chamava `led_player::linear_assignments`, que tinha **`170` e
    /// `× 3` escritos à mão** e recebia `RgbOrder` em vez de `ColorFormat` — dois campos que
    /// o profile declara e que **não chegavam ao fio por esta rota** (TD-019 / DL-2). O arm
    /// DDP, no mesmo `match`, honrava os dois; a assimetria estava a três linhas de
    /// distância.
    ///
    /// Agora os três protocolos partilham o mesmo endereçamento, e ele vive no
    /// `led-hardware-profile` — o dono único do §6. Nenhum valor físico é escrito aqui.
    fn compilar_layout(&self, alvo: &Alvo) -> std::io::Result<CompiledLayout> {
        led_hardware_profile::compile_layout_de(
            led_hardware_profile::Enderecamento {
                ports: self.ports,
                pixels_per_universe: self.pixels_per_universe,
                // A capacidade do NÓ, não a do show: a repartição por porta deriva daqui
                // (§4), e a fatia que este nó recebeu já saiu da repartição por nó.
                max_pixels: self.max_pixels,
                color: self.color,
            },
            alvo.pixel_count as u32,
            1,
            alvo.first_universe,
        )
        .map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("o profile não compila um layout para {} px: {e:?}", alvo.pixel_count),
            )
        })
    }

    pub fn rgb_order(&self) -> RgbOrder {
        match self.color {
            ColorFormat::Rgb(o) => o,
            ColorFormat::Rgbw(o, _) => o,
        }
    }

    /// Quantos pixels cabem num datagrama, **derivado do MTU do profile**.
    pub fn pixels_per_datagram(&self) -> usize {
        self.transport.pixels_per_datagram(
            self.protocol.to_profile(),
            self.color,
            self.pixels_per_universe,
        )
    }

    /// Em quantos datagramas um frame se parte, **derivado do MTU do profile**.
    pub fn datagrams_per_frame(&self) -> u32 {
        self.transport.datagrams_for(
            self.pixel_count as u32,
            self.protocol.to_profile(),
            self.color,
            self.pixels_per_universe,
        )
    }
}

/// **ADR-0025 — a cadência pedida cabe no teto que o nó declara?**
///
/// `refresh_hz` é um **limite**, não uma recomendação: vive na struct que o ADR-0018 chama
/// *"ÚNICO lar dos limites"*, ao lado do `max_pixels` — que já recusa desde o GS4.3. Tratar os
/// dois tetos irmãos de maneira diferente é o que a auditoria A3 veio corrigir.
///
/// # Recusa, nunca clampa
///
/// Baixar o `--tick-ms` sozinho faria o journal registar uma cadência e o fio produzir outra.
/// É o precedente do `Strobe` (ADR-0021): *"estroboscópio que muda de frequência sozinho no
/// palco é pior que parâmetro documentado"*.
///
/// # O limite é alcançável
///
/// A comparação é `>`, não `>=`: pedir exatamente o teto declarado é usar o nó como ele diz
/// que pode ser usado. Há um teste dedicado a esta fronteira, porque é a que se escreve errado.
///
/// # Onde isto **não** corre
///
/// No laço. Esta função é chamada **uma vez**, na abertura do palco. Nenhum relógio novo,
/// nenhum segundo scheduler, `Pacer` intocado.
pub fn cadencia_cabe_no_profile(
    profile: &HardwareProfile,
    tick_ms: u64,
) -> Result<(), String> {
    // `tick_ms == 0` já é tratado pelo laço (`period = tick_ms.max(1)`, que impede busy-loop);
    // aqui usa-se a mesma leitura, para que os dois sítios não possam discordar sobre o que
    // "zero" significa.
    let periodo = tick_ms.max(1);
    let pedida = 1_000.0 / periodo as f64;
    let teto = profile.limits.refresh_hz as f64;
    if pedida > teto {
        return Err(format!(
            "cadencia pedida {pedida:.1} Hz (--tick-ms {tick_ms}) excede o teto de {teto:.0} Hz              declarado por `{}` (ADR-0025). Use --tick-ms >= {} ou corrija o preset",
            profile.identity.model,
            (1_000.0 / teto).ceil() as u64
        ));
    }
    Ok(())
}

/// Encontra o preset pelo nome, ou explica quais existem.
///
/// O daemon **não define hardware**: lê o catálogo do `led-hardware-profile`, que é uma
/// tabela `const` onde acrescentar um nó é uma linha (ADR-0018).
pub fn profile_by_name(nome: &str) -> Result<HardwareProfile, String> {
    let reg = led_hardware_profile::HardwareRegistry::with_builtin();
    reg.profile(nome).ok_or_else(|| {
        let mut nomes: Vec<&str> = reg.names().collect();
        nomes.sort_unstable();
        format!("preset `{nome}` nao existe. Disponiveis: {}", nomes.join(", "))
    })
}

/// Contadores de saída. **Observáveis de propósito**: um erro engolido é indistinguível de
/// sucesso, e é isso que torna um palco escuro difícil de diagnosticar.
#[derive(Debug, Default)]
pub struct OutputStats {
    pub frames_sent: AtomicU64,
    pub errors: AtomicU64,
}

impl OutputStats {
    pub fn frames(&self) -> u64 {
        self.frames_sent.load(Ordering::Relaxed)
    }
    pub fn errors(&self) -> u64 {
        self.errors.load(Ordering::Relaxed)
    }
}

/// A saída do daemon. Uma abstração; o protocolo vive só na construção.
pub struct OutputManager {
    /// Uma por no. Nunca vazia — o `resolve` garante pelo menos um alvo.
    saidas: Vec<Saida>,
    cfg: OutputConfig,
    stats: OutputStats,
    /// A LUT do nó, dobrada **uma vez no arranque** (ADR-0019 §Isolamento do hot-path).
    ///
    /// `None` quando a calibração é a identidade — nesse caso o frame segue **sem cópia e
    /// sem laço**, e o custo de existir esta funcionalidade é exatamente zero.
    lut: Option<CalibrationLut>,
    /// Destino dos pixels corrigidos, dimensionado no arranque. Existe para que o hot path
    /// não aloque, e para que o frame do chamador **nunca** seja mutado: o `Heartbeat`
    /// guarda o último frame válido, e corrigi-lo em cada reenvio escureceria o palco a cada
    /// batida — o mesmo bug cumulativo que o ADR-0019 já tinha apanhado no HAL.
    corrigidos: std::sync::Mutex<Vec<led_core::PixelColor>>,
    /// **A máscara de blackout** (ADR-0017 decisões 1, 2, 5 e 8).
    ///
    /// **Latching** (decisão 5): mantém-se até ser levantada. Um blackout que se desfaz
    /// sozinho é indistinguível de uma falha — por isso não há temporizador aqui.
    ///
    /// **Instantânea** (decisão 8): é um `bool` lido por frame, não uma rampa. Um mecanismo
    /// de segurança não pode ter uma janela em que o palco ainda ilumina.
    ///
    /// Vive **a jusante de `record()`** por construção: quem grava é o `Stage`
    /// (`stage.rs:92`), e a máscara só existe dentro do `send`, que é o passo seguinte
    /// (`stage.rs:93`). O `Heartbeat` reenvia o último frame **real** por este mesmo
    /// `OutputManager`, logo passa pela **mesma** máscara — que é exactamente o desenho da
    /// decisão 1, e a razão de o §4-#9 continuar literalmente verdadeiro: quem zera é a
    /// máscara, e a máscara é comandada.
    blackout: std::sync::atomic::AtomicBool,
    /// Preto, dimensionado no arranque pelo maior alvo. Existe para que apagar o palco **não
    /// aloque no hot path** — a mesma disciplina do `corrigidos` e do `fatia`.
    preto: Vec<led_core::PixelColor>,
}

/// **TD-040 adenda 4 (A2) — o predicado da cobertura, puro:** o primeiro alvo (endereço E porta) que a prova NÃO
/// cobre, ou `None`. Sem sockets nem estado: testado por tabela com alvos de rede
/// (`primeiro_nao_coberto_por_tabela_com_alvos_de_rede`). O `OutputManager::open` só o chama, antes de qualquer
/// primitiva (estrutural `as_primitivas_…_depois_da_cobertura`).
fn primeiro_nao_coberto<'a>(alvos: &'a [Alvo], prova: &SaidaAutorizada) -> Option<&'a Alvo> {
    alvos.iter().find(|a| !prova.cobre(&a.addr))
}

impl OutputManager {
    /// Constrói a saída a partir da configuração. **É o único sítio do projeto que sabe qual
    /// protocolo está em uso.**
    ///
    /// **TD-040 — o ponto de efeito do ADR-0005.** Abrir exige uma [`SaidaAutorizada`] que cubra CADA alvo (endereço
    /// e porta). Só o led-hal a emite: a `WifiBlockGuard` depois de um check com sucesso (ou do override afirmado),
    /// ou a `so_loopback` para alvos todos em loopback. Um alvo não coberto é recusado ANTES de qualquer socket —
    /// esvaziar ou saltar o pré-voo deixa de abrir a saída (K8–K11 da ronda 8d do TD-029).
    #[expect(clippy::disallowed_types, clippy::disallowed_methods, reason = "TD-040: o único ponto de saída de show, depois da prova")]
    pub fn open(cfg: OutputConfig, prova: &SaidaAutorizada) -> std::io::Result<Self> {
        // TD-040 adenda 4 (P-a): uma prova emitida por uma sonda INJETADA só abre saídas nos testes unitários deste crate.
        // Em qualquer outro artefacto — binários, testes de integração, exemplos; debug ou release; com quaisquer
        // features — `cfg!(test)` é falso e a prova é recusada antes de qualquer socket. Limite: um
        // `RUSTFLAGS="--cfg test"` deliberado (gate `nenhum_caminho_de_build_liga_cfg_test`, risco residual do accept).
        if prova.de_sonda_injetada() && !cfg!(test) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("prova de sonda injetada ({}) recusada: só existe nos testes (ADR-0005, TD-040)", prova.sonda()),
            ));
        }
        if let Some(alvo) = primeiro_nao_coberto(&cfg.alvos, prova) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("alvo nao autorizado pela prova de rede (ADR-0005, TD-040): {}", alvo.addr),
            ));
        }
        // **Uma saída por alvo, construída pelo MESMO `match`.** Não há um caminho para um nó
        // e outro para N: o que muda é quantas vezes se percorre a lista (ADR-0029 §1). Um
        // segundo construtor seria a assimetria que este ADR existe para impedir.
        let mut saidas: Vec<Saida> = Vec::with_capacity(cfg.alvos.len());
        for alvo in &cfg.alvos {
            let out: Box<dyn ProtocolOutput> = match cfg.protocol {
                // `with_limits`, não `with_format`: é aqui que o MTU declarado deixa de ser
                // decorativo e passa a decidir onde o frame se parte.
                //
                // E o `with_pixel_offset` é o TD-016: sem ele, os cinco nós receberiam todos
                // o intervalo a partir de zero e acenderiam a mesma coisa.
                OutputProtocol::Ddp => Box::new(
                    led_player::DdpOutput::with_limits(
                        alvo.addr,
                        alvo.pixel_count,
                        cfg.color,
                        cfg.pixels_per_datagram(),
                        cfg.pixels_per_universe,
                    )?
                    .with_pixel_offset(alvo.pixel_offset),
                ),
                OutputProtocol::ArtNet => {
                    // O layout é da FATIA deste nó, e o `first_universe` é dele: é assim que
                    // o equivalente do offset chega ao Art-Net.
                    let layout = cfg.compilar_layout(alvo)?;
                    let dev = led_protocols::ArtNetDevice::unicast(1, alvo.addr)?;
                    Box::new(Hal::new(layout, vec![dev]))
                }
                OutputProtocol::Sacn => {
                    let layout = cfg.compilar_layout(alvo)?;
                    // CID fixo e nome próprio: um receptor E1.31 distingue fontes por CID, e
                    // dois senders com o mesmo CID seriam indistinguíveis no diagnóstico.
                    let cid = *b"LUMYX-DAEMON-001";
                    let dev =
                        led_protocols::SacnDevice::unicast(1, alvo.addr, cid, "lumyx-daemon")?;
                    Box::new(Hal::new(layout, vec![dev]))
                }
            };
            saidas.push(Saida {
                out,
                alvo: *alvo,
                // Dimensionado no arranque, como o `corrigidos`: a fatia deste nó não muda
                // de tamanho durante o show.
                fatia: std::sync::Mutex::new(vec![
                    led_core::PixelColor { r: 0, g: 0, b: 0 };
                    alvo.pixel_count
                ]),
                stats: OutputStats::default(),
            });
        }
        // Identidade não é calibração: gamma 1.0 com brilho 1.0 não muda byte algum, e
        // construir a LUT nesse caso só acrescentaria trabalho por frame.
        let c = cfg.calibration;
        let lut = if c.gamma == 1.0 && c.brightness == 1.0 {
            None
        } else {
            Some(CalibrationLut::new(c.gamma, c.brightness))
        };
        let corrigidos = std::sync::Mutex::new(vec![
            led_core::PixelColor { r: 0, g: 0, b: 0 };
            cfg.pixel_count
        ]);
        // Dimensionado pelo MAIOR consumidor possível: o caminho rápido do alvo único envia o
        // frame inteiro, e os outros enviam a sua fatia. Tomar o máximo dos dois evita que
        // apagar o palco precise de alocar — que é o que o gate de hot-path proíbe.
        let maior_fatia = saidas.iter().map(|s| s.alvo.pixel_count).max().unwrap_or(0);
        let preto =
            vec![led_core::PixelColor { r: 0, g: 0, b: 0 }; maior_fatia.max(cfg.pixel_count)];
        Ok(Self {
            saidas,
            cfg,
            stats: OutputStats::default(),
            lut,
            corrigidos,
            blackout: std::sync::atomic::AtomicBool::new(false),
            preto,
        })
    }

    /// Aciona o blackout. **Latching** — mantém-se até `blackout_levantar` (decisão 5).
    ///
    /// Devolve `true` se **mudou** o estado. Um segundo accionamento devolve `false`: o
    /// chamador consegue distinguir *"apaguei agora"* de *"já estava apagado"* sem manter
    /// contabilidade própria, e é isso que o log auditável da decisão 6 precisa de saber.
    ///
    /// **Não** grava nada: o `record()` do heartbeat continua a ver só frames reais
    /// (decisão 3). Apagar é uma máscara de saída, não conteúdo.
    pub fn blackout_accionar(&self) -> bool {
        !self.blackout.swap(true, Ordering::SeqCst)
    }

    /// Levanta o blackout. O `restore` é **trivial** e não precisa de rastrear nada: o último
    /// frame não-preto é o único que alguma vez foi gravado (decisão 1, Q4 do ADR).
    ///
    /// Devolve `true` se mudou o estado.
    pub fn blackout_levantar(&self) -> bool {
        self.blackout.swap(false, Ordering::SeqCst)
    }

    /// O estado **visível** exigido pela decisão 5. Sem isto, o latching seria invisível — e
    /// um palco apagado sem indicação é indistinguível de um palco avariado.
    pub fn blackout_activo(&self) -> bool {
        self.blackout.load(Ordering::SeqCst)
    }

    pub fn config(&self) -> &OutputConfig {
        &self.cfg
    }

    /// As estatísticas **agregadas**. Existem porque o `Heartbeat` e o journal falam de "a
    /// saída" como um todo.
    ///
    /// ⚠️ Para saber se um nó específico está vivo, use [`OutputManager::por_alvo`]. Um
    /// agregado **não distingue** cinco nós a funcionar de quatro a funcionar e um morto —
    /// e é essa distinção que o ADR-0029 §5 obriga a manter observável.
    pub fn stats(&self) -> &OutputStats {
        &self.stats
    }

    /// **As estatísticas de cada nó, com o endereço.** É isto que impede um nó em silêncio de
    /// ser indistinguível de um nó a funcionar (ADR-0029 §5).
    pub fn por_alvo(&self) -> Vec<(SocketAddr, u64, u64)> {
        self.saidas
            .iter()
            .map(|s| (s.alvo.addr, s.stats.frames(), s.stats.errors()))
            .collect()
    }

    /// Envia um frame. Conta sucesso e erro; **devolve o erro**, nunca o engole.
    ///
    /// # A calibração acontece aqui, e é por isso que vale para os três protocolos
    ///
    /// Este é o **único** ponto entre o show e o fio (ADR-0019 Emenda 1). Aplicá-la aqui é o
    /// que impede a assimetria de a ter no Art-Net e não no DDP — que contorna o HAL e por
    /// isso nunca teve onde a receber.
    pub fn send(&self, frame: &LogicalFrame) -> Result<(), OutputError> {
        let Some(lut) = &self.lut else {
            return self.enviar(frame);
        };
        let corrigido = {
            let mut buf = self.corrigidos.lock().expect("buffer de calibração");
            if buf.len() != frame.pixels.len() {
                buf.resize(frame.pixels.len(), led_core::PixelColor { r: 0, g: 0, b: 0 });
            }
            for (dst, src) in buf.iter_mut().zip(frame.pixels.iter()) {
                // Por **canal**, antes de o mapper conhecer a ordem do nó: a correção é
                // óptica e não sabe (nem precisa de saber) em que ordem os bytes vão sair.
                dst.r = lut.map(src.r);
                dst.g = lut.map(src.g);
                dst.b = lut.map(src.b);
            }
            LogicalFrame::new(buf.clone(), frame.timestamp_ms)
        };
        self.enviar(&corrigido)
    }

    /// O envio propriamente dito, com a contabilidade. Separado para que **um só sítio**
    /// conte frames e erros, calibrado ou não.
    fn enviar(&self, frame: &LogicalFrame) -> Result<(), OutputError> {
        let mut primeiro_erro: Option<OutputError> = None;
        // Lido **uma vez por frame**, não por nó: os nós de um mesmo frame têm de partilhar o
        // mesmo veredito, senão um blackout accionado a meio do fan-out apagaria metade do
        // rig e deixaria a outra metade acesa — indistinguível de uma falha parcial.
        let apagar_palco = self.blackout.load(Ordering::SeqCst);

        for s in &self.saidas {
            // **O escape é por nó** (decisão 7): um traje autónomo declarado não é apagado
            // por um botão de consola. É aqui — e só aqui — que a decisão 7 se exerce.
            let apagar = apagar_palco && !s.alvo.escapa_blackout;
            // **Caminho rápido do alvo único**: um nó que começa em 0 e cobre o show inteiro
            // recebe o frame tal como veio, sem cópia. É o caminho validado em hardware
            // (94/94 frames, 2026-07-20), e esta fatia não pode torná-lo mais caro.
            let r = if apagar {
                // **A máscara.** Preto pré-alocado, fatiado ao tamanho que este nó receberia
                // — o mesmo tamanho, para que o blackout não mude o enquadramento no fio.
                //
                // O `to_vec` custa uma alocação por nó, e isso é declarado em vez de
                // escondido: `LogicalFrame` **possui** o `Vec` e não há construtor por
                // empréstimo; dar-lhe um seria mexer no `led-core`, que é contrato canónico.
                // É a mesma ordem de grandeza da LUT de calibração que a Emenda 1 do ADR-0019
                // já aceitou nesta exacta fronteira — e, ao contrário dela, só acontece
                // enquanto o palco está apagado, que não é o regime do show.
                //
                // Com o blackout **desligado** este ramo nem é tocado: o custo de a
                // funcionalidade existir é um load atómico por frame.
                let n = if self.saidas.len() == 1 && s.alvo.pixel_offset == 0 {
                    frame.pixels.len()
                } else {
                    s.alvo.pixel_count
                }
                .min(self.preto.len());
                s.out.send_frame(&LogicalFrame::new(self.preto[..n].to_vec(), frame.timestamp_ms))
            } else if self.saidas.len() == 1 && s.alvo.pixel_offset == 0 {
                s.out.send_frame(frame)
            } else {
                // Cada nó recebe a **sua fatia**; o `pixel_offset` diz ao destino onde ela
                // começa. Um frame mais curto que a fatia não é erro — é um show menor que o
                // rig, e o que falta fica no último valor em vez de piscar a preto.
                let inicio = s.alvo.pixel_offset as usize;
                let fim = (inicio + s.alvo.pixel_count).min(frame.pixels.len());
                let mut buf = s.fatia.lock().expect("buffer da fatia");
                if inicio < fim {
                    let n = fim - inicio;
                    buf[..n].copy_from_slice(&frame.pixels[inicio..fim]);
                }
                s.out.send_frame(&LogicalFrame::new(buf.clone(), frame.timestamp_ms))
            };

            match r {
                Ok(()) => {
                    s.stats.frames_sent.fetch_add(1, Ordering::Relaxed);
                    self.stats.frames_sent.fetch_add(1, Ordering::Relaxed);
                }
                Err(e) => {
                    // **Um cabo partido no robô 3 não pode apagar os robôs 1, 2, 4 e 5**
                    // (ADR-0029 §5). O erro é contado no alvo E no agregado, e o laço
                    // continua para os outros; devolve-se o primeiro para quem quiser saber.
                    s.stats.errors.fetch_add(1, Ordering::Relaxed);
                    self.stats.errors.fetch_add(1, Ordering::Relaxed);
                    primeiro_erro.get_or_insert(e);
                }
            }
        }

        match primeiro_erro {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

/// Uma saída **por nó**: o driver, o alvo, o buffer da sua fatia e a sua contabilidade.
///
/// As estatísticas são **por alvo** de propósito. Somá-las tornaria um nó morto
/// indistinguível de um nó vivo — que é a observabilidade a mentir (ADR-0026 §9), e é
/// precisamente o que o operador precisa de ver com cinco robôs no palco.
struct Saida {
    out: Box<dyn ProtocolOutput>,
    alvo: Alvo,
    /// Dimensionado no arranque. Só é usado quando há mais de um alvo.
    fatia: std::sync::Mutex<Vec<led_core::PixelColor>>,
    stats: OutputStats,
}

/// **`OutputManager` é ele próprio um `ProtocolOutput`.**
///
/// É isto que faz o `Heartbeat` do `led-hal` usar exatamente o mesmo remetente que o laço:
/// o keep-alive conta nas mesmas estatísticas e sai pelo mesmo socket. Um segundo caminho
/// para o heartbeat seria a definição de caminho paralelo.
impl led_core::ProtocolOutput for OutputManager {
    fn send_frame(&self, frame: &LogicalFrame) -> Result<(), OutputError> {
        self.send(frame)
    }
    /// A **soma** dos universos de todos os nós.
    ///
    /// Aqui somar é correcto, ao contrário das estatísticas: o `universe_count` descreve a
    /// dimensão do rig, e cinco nós de 28 universos ocupam 140. Não é um veredito sobre
    /// saúde — é uma contagem, e uma contagem agrega.
    fn universe_count(&self) -> u16 {
        self.saidas.iter().map(|s| s.out.universe_count()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **O nó morto portátil.** Uma porta local sem ouvinte: o primeiro envio passa, o ICMP
    /// port-unreachable volta, e o envio seguinte falha.
    ///
    /// Medido nas duas plataformas (C0.3, `probe/no-morto-portatil`): premissa válida em
    /// **30/30** tentativas em Ubuntu e macOS, erro em ≤ 76 µs, e um alvo **vivo** nunca
    /// falha dentro do prazo. Foi a única técnica encontrada que serve nos dois sistemas sem
    /// privilégios, sem rota e sem broadcast/multicast.
    ///
    /// `#[cfg(unix)]`: o único consumidor é um teste só-unix (ver
    /// `um_no_em_falha_nao_derruba_os_outros_e_a_perda_e_atribuida`); fora de unix seria
    /// `dead_code`, e o `clippy -D warnings` do job windows reprovaria.
    #[cfg(unix)]
    pub(super) const ALVO_MORTO: &str = "127.0.0.1:1";

    /// Envia até o alvo `indice` acusar erro, e devolve **quantos envios** foram precisos.
    ///
    /// ## Porque é um laço e não um `sleep`
    ///
    /// O erro chega quando o ICMP volta, e o número de envios até lá **não é fixo**: medido,
    /// é exactamente 2 em Ubuntu e até **9** no runner macOS. Um teste que assumisse "falha
    /// no segundo envio" seria estável no Linux e instável no macOS — o pior tipo de falha,
    /// porque só aparece na CI. E um `sleep` fixo seria a violação do TD-003: esperar uma
    /// quantidade arbitrária de tempo em vez de observar a condição.
    ///
    /// **Entra em pânico se a premissa não se estabelecer.** Se alguém puser um serviço na
    /// porta 1 do runner, o nó deixa de morrer — e isso não pode virar um verde silencioso.
    #[cfg(unix)] // mesmo gate e mesma razão do `ALVO_MORTO`
    pub(super) fn enviar_ate_o_no_morrer(
        mgr: &OutputManager,
        pixels: &[led_core::PixelColor],
        indice: usize,
    ) -> u32 {
        // Quatro ordens de grandeza acima do máximo medido (76 µs). Generoso de propósito:
        // um runner lento atrasa o teste, nunca o parte.
        let prazo = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut enviados = 0u32;
        while std::time::Instant::now() < prazo {
            enviados += 1;
            let _ = mgr.send(&LogicalFrame::new(pixels.to_vec(), 0));
            if mgr.por_alvo()[indice].2 > 0 {
                return enviados;
            }
            std::thread::yield_now();
        }
        panic!(
            "a condição de nó morto NÃO foi estabelecida em {enviados} envios: o alvo {indice} \
             ({ALVO_MORTO}) nunca acusou erro.\n  Ou há um ouvinte nessa porta, ou o stack \
             deixou de devolver o erro — nos dois casos este teste deixou de exercitar o \
             ADR-0029 §5, e passar seria pior que reprovar.\n  estado: {:?}",
            mgr.por_alvo()
        )
    }

    /// Atalho dos testes: preset → configuração resolvida. **Passa pelo mesmo caminho da
    /// produção** — se `resolve` deixar de consultar o profile, estes testes vêem.
    fn cfg_de(preset: &str, addr: &str, px: usize) -> OutputConfig {
        let perfil = profile_by_name(preset).expect("preset do catálogo");
        // O universo é declarado por alvo e **obrigatório** nos protocolos que o usam
        // (ADR-0029 §7). O atalho escreve o que cada preset exige, para continuar a
        // atravessar o mesmo caminho da produção nos três protocolos.
        // O universo **mínimo válido do protocolo**, derivado da faixa — não `0` escrito à
        // mão. `0` é válido em Art-Net e inválido em sACN (ADR-0029 §7.1), e um literal aqui
        // faria estes atalhos recusarem metade do catálogo.
        let protocolo = OutputProtocol::from_profile(perfil.capabilities.protocol);
        let spec = match protocolo.faixa_de_universos() {
            Some((min, _)) => format!("{addr}@{min}"),
            None => addr.to_string(),
        };
        OutputConfig::resolve(&perfil, &spec, px).expect("resolver")
    }

    // ── ADR-0029 §2 · a repartição derivada ──────────────────────────────────────
    //
    // Estes testes exercitam `repartir` **directamente**. Os dois testes de fan-out abaixo
    // escrevem `cfg.alvos` à mão para isolar o envio, e por isso não provariam nada sobre a
    // derivação: sem esta secção, `repartir` teria zero cobertura.

    /// Cada nó enche até ao `max_pixels`; **o resto fica no último**.
    #[test]
    fn a_reparticao_enche_cada_no_e_deixa_o_resto_no_ultimo() {
        // Exacto: 5 × 1240 = 6200, o tamanho do rig real.
        assert_eq!(
            repartir(6200, 1240, 5).unwrap(),
            vec![(0, 1240), (1240, 1240), (2480, 1240), (3720, 1240), (4960, 1240)]
        );
        // Com resto: o último leva 500, não 833 espalhados.
        assert_eq!(repartir(2500, 1000, 3).unwrap(), vec![(0, 1000), (1000, 1000), (2000, 500)]);
    }

    /// **A propriedade que justifica o desenho.** Acrescentar um nó no fim não pode mexer nas
    /// fatias dos anteriores — senão ligar o robô 6 obrigaria a reconfigurar os cinco.
    #[test]
    fn acrescentar_um_no_no_fim_nao_mexe_nas_fatias_anteriores() {
        let cinco = repartir(6200, 1240, 5).unwrap();
        let seis = repartir(6200 + 300, 1240, 6).unwrap();
        assert_eq!(&seis[..5], &cinco[..], "as cinco primeiras fatias tem de ficar iguais");
        assert_eq!(seis[5], (6200, 300));
    }

    /// **Com um alvo, nada mudou.** É esta a garantia de que a fatia N=1 continua a ser o
    /// caminho validado em hardware, e não um caso particular de código novo.
    #[test]
    fn com_um_alvo_a_fatia_e_o_show_inteiro_e_o_offset_e_zero() {
        assert_eq!(repartir(720, 1500, 1).unwrap(), vec![(0, 720)]);
        assert_eq!(repartir(1500, 1500, 1).unwrap(), vec![(0, 1500)], "exactamente no limite");
    }

    /// Um show maior que a soma dos nós é **recusado na construção**, e a mensagem traz os
    /// dois números — sem eles o operador não sabe se acrescenta nós ou encurta o show.
    #[test]
    fn um_show_maior_que_a_soma_dos_nos_e_recusado() {
        let e = repartir(6201, 1240, 5).unwrap_err();
        assert!(e.contains("6201") && e.contains("1240") && e.contains("6200"), "{e}");
        // E um passo abaixo passa: a fronteira é uma linha, não uma zona.
        assert!(repartir(6200, 1240, 5).is_ok());
    }

    /// **Um nó que ficaria sem píxeis é recusado.** Abrir um socket que nunca envia esconde
    /// um engano do operador até alguém reparar no palco.
    #[test]
    fn um_no_sem_pixeis_e_recusado_em_vez_de_aberto_em_silencio() {
        let e = repartir(1000, 1000, 3).unwrap_err();
        assert!(e.contains("sem píxeis"), "{e}");
        // 1001 já ocupa o segundo nó, e três continuam a ser demais.
        assert!(repartir(1001, 1000, 2).is_ok());
        assert!(repartir(1001, 1000, 3).is_err());
    }

    /// **A derivação chega ao `Alvo`** — e não fica só na função pura.
    ///
    /// Vai pelo `from_profile_muitos`, que é o construtor real, com o preset do rig.
    #[test]
    fn cinco_enderecos_produzem_cinco_alvos_com_offsets_derivados() {
        let perfil = profile_by_name("esp32-poe-wled-ddp").unwrap();
        // DDP: universo 0 e nunca consultado — o protocolo endereça por byte.
        let addrs: Vec<(SocketAddr, u16)> = (1..=5)
            .map(|i| (format!("192.168.2.{}:4048", 155 + i).parse().unwrap(), 0))
            .collect();

        // **A premissa, afirmada em vez de assumida.** Os offsets abaixo são escritos à mão
        // de propósito — é o precedente do teste de MTU do GS4.3: o valor de uma comparação
        // está em ela ter **duas fontes independentes**, e calcular o esperado a partir do
        // mesmo `max_pixels` que a produção usa colaria as duas. Sem esta linha, mudar o
        // preset faria o teste reprovar sem dizer porquê.
        assert_eq!(
            perfil.limits.max_pixels, 1500,
            "este teste assume o max_pixels deste preset; se ele mudou, actualize os offsets"
        );
        let cfg = OutputConfig::from_profile_muitos(&perfil, &addrs, 6200).expect("resolver");

        assert_eq!(cfg.alvos.len(), 5);
        let offsets: Vec<u32> = cfg.alvos.iter().map(|a| a.pixel_offset).collect();
        let contas: Vec<usize> = cfg.alvos.iter().map(|a| a.pixel_count).collect();
        assert_eq!(offsets, vec![0, 1500, 3000, 4500, 6000]);
        assert_eq!(contas, vec![1500, 1500, 1500, 1500, 200], "o resto fica no ultimo");
        assert_eq!(contas.iter().sum::<usize>(), 6200, "as fatias cobrem o show inteiro");

        // **O universo é o DECLARADO por alvo** (ADR-0029 §7) — deixou de haver um valor
        // global. Aqui todos foram declarados 0 porque o preset é DDP, que os ignora.
        assert_eq!(
            cfg.alvos.iter().map(|a| a.first_universe).collect::<Vec<_>>(),
            vec![0, 0, 0, 0, 0],
            "o universo vem de cada spec, nao de um parametro global"
        );
    }

    /// O mesmo endereço duas vezes é engano do operador, e os dois fluxos pisariam-se no fio.
    #[test]
    fn o_mesmo_endereco_duas_vezes_e_recusado() {
        let perfil = profile_by_name("esp32-poe-wled-ddp").unwrap();
        let a: SocketAddr = "192.168.2.156:4048".parse().unwrap();
        let b: SocketAddr = "192.168.2.157:4048".parse().unwrap();
        // 3000 px em nós de 1500: os dois enchem, portanto o **único** motivo de recusa
        // possível é a repetição. Com um total pequeno, a recusa viria de "nó sem píxeis" e
        // o teste passaria sem exercitar nada do que afirma.
        let e = OutputConfig::from_profile_muitos(&perfil, &[(a, 0), (b, 0), (a, 0)], 3000).unwrap_err();
        assert!(e.contains("duas vezes"), "{e}");
        assert!(OutputConfig::from_profile_muitos(&perfil, &[(a, 0), (b, 0)], 3000).is_ok());
    }

    /// **ADR-0029 — cinco nós, cinco sockets, cada um com a SUA fatia.**
    ///
    /// É o rig real em miniatura: cinco WLED, cada um com o seu pedaço do show. O que este
    /// teste protege é a diferença entre *acender o palco* e *acender cinco vezes o mesmo
    /// robô* — que é o que acontecia antes do TD-016, e que **parece funcionar**.
    #[test]
    fn cinco_nos_recebem_cada_um_a_sua_fatia_e_nao_todos_a_mesma() {
        use led_protocols::parse_ddp_packet;
        use std::net::UdpSocket;

        const NOS: usize = 5;
        const POR_NO: usize = 8;

        // Cinco receptores reais. Nada de mocks: se o fan-out não abrir cinco sockets, os
        // que faltarem não recebem nada e o teste diz qual.
        let recetores: Vec<UdpSocket> = (0..NOS)
            .map(|_| {
                let s = UdpSocket::bind("127.0.0.1:0").unwrap();
                s.set_read_timeout(Some(std::time::Duration::from_millis(300))).unwrap();
                s
            })
            .collect();

        let mut cfg = cfg_de("esp32-poe-wled-ddp", "127.0.0.1", NOS * POR_NO);
        // **Calibração neutralizada**, pelo mesmo motivo que o `wled_driver.rs` o faz: este
        // teste isola o ENDEREÇAMENTO, e com gamma activa mediria duas coisas ao mesmo tempo
        // sem provar bem nenhuma. A calibração tem o seu ficheiro próprio.
        cfg.calibration =
            led_hardware_profile::Calibration { gamma: 1.0, brightness: 1.0 };
        cfg.alvos = recetores
            .iter()
            .enumerate()
            .map(|(i, r)| Alvo {
                addr: r.local_addr().unwrap(),
                first_universe: 1,
                pixel_offset: (i * POR_NO) as u32,
                pixel_count: POR_NO,
                escapa_blackout: false,
            })
            .collect();

        let cfg_ordem = cfg.rgb_order();
        let mgr = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }.expect("abrir cinco saidas");

        // Cada pixel leva o índice do seu NÓ no canal vermelho. Assim o que chega a cada
        // socket identifica de quem era a fatia — e um nó que receba a fatia errada é
        // imediatamente visível, em vez de exigir aritmética sobre offsets.
        let pixels: Vec<led_core::PixelColor> = (0..NOS * POR_NO)
            .map(|i| led_core::PixelColor { r: (i / POR_NO) as u8, g: 0, b: 0 })
            .collect();
        mgr.send(&LogicalFrame::new(pixels, 0)).expect("envio para os cinco");

        let mut buf = [0u8; 2048];
        for (i, r) in recetores.iter().enumerate() {
            let (n, _) = r.recv_from(&mut buf).unwrap_or_else(|e| {
                panic!("o no {i} NAO recebeu nada — o fan-out nao chegou la: {e}")
            });
            let p = parse_ddp_packet(&buf[..n]).expect("datagrama DDP valido");

            assert_eq!(
                p.offset_bytes,
                (i * POR_NO * 3) as u32,
                "no {i}: o offset tem de ser o DELE, em bytes"
            );
            // O preset e **GRB**: o vermelho e o SEGUNDO byte. O indice vem do proprio
            // profile em vez de escrito a mao — senao este teste partia-se em silencio no dia
            // em que o preset mudasse de ordem, que e o defeito que o GS4.3 apanhou.
            let r_idx = match cfg_ordem {
                RgbOrder::Rgb => 0,
                RgbOrder::Grb => 1,
                RgbOrder::Bgr => 2,
            };
            assert!(
                p.payload.chunks(3).all(|px| px[r_idx] == i as u8),
                "no {i} recebeu a fatia de OUTRO no: vermelho={} (indice {r_idx}, ordem {cfg_ordem:?})",
                p.payload.get(r_idx).copied().unwrap_or(255)
            );
        }

        // **O controlo negativo do conjunto.** Se todos tivessem recebido a mesma coisa, as
        // asserções acima já teriam falhado — mas esta afirma a propriedade directamente, e
        // é a que descreve o defeito em palavras do operador.
        let por_alvo = mgr.por_alvo();
        assert_eq!(por_alvo.len(), NOS, "cinco alvos, cinco contabilidades");
        assert!(
            por_alvo.iter().all(|(_, frames, erros)| *frames == 1 && *erros == 0),
            "cada no tem de contar o SEU envio: {por_alvo:?}"
        );
    }

    /// **Um nó morto não apaga os outros, e não desaparece da contabilidade** (ADR-0029 §5).
    ///
    /// ## Como se mata um nó de forma portátil
    ///
    /// O alvo do meio é [`ALVO_MORTO`]: uma porta local sem ouvinte. O primeiro envio passa,
    /// o ICMP port-unreachable volta, e o envio seguinte falha. Foi **medido nas duas
    /// plataformas** (C0.3, Ubuntu + macOS): premissa válida em 30/30 tentativas, erro em
    /// ≤ 76 µs, e um alvo **vivo** nunca falha — o controlo negativo que separa "o nó morreu"
    /// de "o laço partiu-se por outra razão".
    ///
    /// A versão anterior usava `255.255.255.255:1`, que só funciona em macOS: em Linux é o
    /// **`connect`** que falha, o que rebenta o `open()` e nunca chega a exercitar o §5.
    ///
    /// ## Só unix (TD-021)
    ///
    /// A premissa do C0 foi medida **só em Ubuntu e macOS**. No Windows o ICMP
    /// port-unreachable não chega ao `send` UDP como erro: o run 45278965537 (job
    /// 138058062748) mediu 392 091 envios sem um único erro no alvo morto, e a guarda de
    /// premissa reprovou — como devia, em vez de passar vacuamente. Não há hoje técnica de nó
    /// morto medida no Windows, e o `led-daemon` recusa arrancar fora de unix desde `f574ca2`;
    /// por isso o teste é gated em vez de adaptado. **Perda de cobertura registada no TD-021**:
    /// o isolamento por nó (ADR-0029 §5) não é exercitado no Windows.
    #[cfg(unix)]
    #[test]
    fn um_no_em_falha_nao_derruba_os_outros_e_a_perda_e_atribuida() {
        use std::net::UdpSocket;

        let vivo1 = UdpSocket::bind("127.0.0.1:0").unwrap();
        vivo1.set_read_timeout(Some(std::time::Duration::from_millis(300))).unwrap();
        let vivo2 = UdpSocket::bind("127.0.0.1:0").unwrap();
        vivo2.set_read_timeout(Some(std::time::Duration::from_millis(300))).unwrap();

        let mut cfg = cfg_de("esp32-poe-wled-ddp", "127.0.0.1", 24);
        cfg.alvos = vec![
            Alvo {
                addr: vivo1.local_addr().unwrap(),
                first_universe: 1,
                pixel_offset: 0,
                pixel_count: 8,
                escapa_blackout: false,
            },
            // O nó morto. Ver [`ALVO_MORTO`] e a doc deste teste.
            Alvo {
                addr: ALVO_MORTO.parse().unwrap(),
                first_universe: 1,
                pixel_offset: 8,
                pixel_count: 8,
                escapa_blackout: false,
            },
            Alvo {
                addr: vivo2.local_addr().unwrap(),
                first_universe: 1,
                pixel_offset: 16,
                pixel_count: 8,
                escapa_blackout: false,
            },
        ];

        // O `connect` a `127.0.0.1:1` passa nos dois sistemas (medido, C0.3); é o `send`
        // seguinte que falha. Um erro aqui é um cenário diferente do que este teste descreve
        // — nunca um motivo para passar em silêncio.
        let mgr = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }
            .expect("o `connect` a 127.0.0.1:1 passa em Ubuntu e macOS; se a abertura falhou, \
                     este teste deixou de exercitar o que afirma");

        let pixels = vec![led_core::PixelColor { r: 9, g: 0, b: 0 }; 24];
        let enviados = enviar_ate_o_no_morrer(&mgr, &pixels, 1);
        let por_alvo = mgr.por_alvo();

        assert_eq!(por_alvo.len(), 3, "tres alvos, tres contabilidades: {por_alvo:?}");

        // **Os vivos acendem, e é isso que separa "um nó falhou" de "a saída falhou".**
        let mut buf = [0u8; 2048];
        assert!(vivo1.recv_from(&mut buf).is_ok(), "o no 1 tem de acender apesar do no 2");
        assert!(vivo2.recv_from(&mut buf).is_ok(), "o no 3 tem de acender apesar do no 2");

        // **A perda é atribuída, e é isso que este teste existe para provar.**
        //
        // Uma versão anterior somava tudo e afirmava `frames + erros == 3` — verdade
        // **sempre**, porque cada alvo incrementa exactamente um dos dois contadores. Passava
        // idêntica se o nó do meio tivesse enviado com sucesso: um gate que não distingue os
        // dois mundos não prova nenhum (KB-012).
        for i in [0usize, 2] {
            let (addr, frames, erros) = por_alvo[i];
            assert_eq!(
                (frames, erros),
                (u64::from(enviados), 0u64),
                "o no vivo {i} ({addr}) tinha de contar os {enviados} envios sem um unico erro, \
                 veio ({frames}, {erros}).\n  completo: {por_alvo:?}"
            );
        }
        let (addr_morto, frames_morto, erros_morto) = por_alvo[1];
        assert!(
            erros_morto > 0 && frames_morto < u64::from(enviados),
            "o no morto ({addr_morto}) tinha de acusar pelo menos um erro E perder pelo menos \
             um envio; veio (frames={frames_morto}, erros={erros_morto}) em {enviados} envios.\
             \n  completo: {por_alvo:?}"
        );
    }

    fn preset_de(proto: &str) -> &'static str {
        match proto {
            "ddp" => "esp32-poe-wled-ddp",
            "artnet" => "esp32-devkit-wled-artnet",
            "sacn" => "falcon-f16v3-sacn",
            outro => panic!("sem preset para {outro}"),
        }
    }
    use led_core::PixelColor;
    use std::net::UdpSocket;

    fn frame(n: usize, v: u8) -> LogicalFrame {
        LogicalFrame::new(vec![PixelColor { r: v, g: v / 2, b: v / 3 }; n], 0)
    }

    /// Abre um socket UDP num porto livre e devolve `(socket, addr)`.
    fn recetor() -> (UdpSocket, SocketAddr) {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
        let a = s.local_addr().unwrap();
        (s, a)
    }

    #[test]
    fn parse_de_configuracao() {
        let c = cfg_de("esp32-poe-wled-ddp", "127.0.0.1", 720);
        assert_eq!(c.protocol, OutputProtocol::Ddp);
        assert_eq!(c.primeiro().addr.port(), DDP_PORT, "porta omitida cai no padrão do protocolo");

        assert_eq!(
            cfg_de("esp32-devkit-wled-artnet", "127.0.0.1", 10).primeiro().addr.port(),
            ARTNET_PORT
        );
        assert_eq!(cfg_de("falcon-f16v3-sacn", "127.0.0.1", 10).primeiro().addr.port(), SACN_PORT);
        assert_eq!(
            cfg_de("esp32-poe-wled-ddp", "127.0.0.1:9999", 10).primeiro().addr.port(),
            9999,
            "porta explícita vence o padrão"
        );
    }

    /// **ADR-0029 §7.1 — a faixa é do PROTOCOLO, e as fronteiras são testadas nos dois lados.**
    ///
    /// A versão anterior deste teste usava `@0` para os três protocolos e afirmava que
    /// passava nos dois que usam universos. Isso **fixava um defeito como esperado**: `0` não
    /// é um universo E1.31. Um teste que nunca sai da faixa não pode descobrir que a faixa
    /// está errada.
    #[test]
    fn a_faixa_de_universos_e_por_protocolo_e_as_fronteiras_recusam() {
        // (preset, aceites, recusados) — os valores vêm do ADR-0029 §7.1, que os leu do
        // `artnet.rs` e do `packet.rs`.
        let casos: &[(&str, &[u16], &[u16])] = &[
            ("esp32-devkit-wled-artnet", &[0, 32_767], &[32_768]),
            ("falcon-f16v3-sacn", &[1, 63_999], &[0, 64_000]),
        ];
        for (preset, aceites, recusados) in casos {
            let p = profile_by_name(preset).unwrap();
            let proto = OutputProtocol::from_profile(p.capabilities.protocol);
            let (min, max) = proto.faixa_de_universos().expect("usa universos");

            for u in *aceites {
                let r = OutputConfig::resolve(&p, &format!("127.0.0.1@{u}"), 8);
                assert!(r.is_ok(), "{preset}: @{u} está em {min}..={max} e tem de passar: {:?}", r.err());
            }
            for u in *recusados {
                let e = OutputConfig::resolve(&p, &format!("127.0.0.1@{u}"), 8)
                    .expect_err(&format!("{preset}: @{u} está fora de {min}..={max} e tem de recusar"));
                assert!(e.contains("fora da faixa"), "{preset}@{u}: {e}");
            }
        }

        // **O controlo negativo do conjunto.** `0` é o único valor que separa os dois
        // protocolos: válido em Art-Net, inválido em sACN. Se as faixas alguma vez forem
        // unificadas, é esta asserção que o diz — e nenhuma das de cima o faria sozinha.
        let artnet = profile_by_name("esp32-devkit-wled-artnet").unwrap();
        let sacn = profile_by_name("falcon-f16v3-sacn").unwrap();
        assert!(
            OutputConfig::resolve(&artnet, "127.0.0.1@0", 8).is_ok(),
            "Art-Net: o universo 0 é válido — foi o que a bancada de 2026-07-23 mediu"
        );
        assert!(
            OutputConfig::resolve(&sacn, "127.0.0.1@0", 8).is_err(),
            "sACN: o universo 0 NÃO existe em E1.31 — a sintaxe é comum, a semântica não"
        );
    }

    /// **A obrigatoriedade e a proibição do `@`, por protocolo.** Complementa a faixa: aqui a
    /// pergunta é *se* o universo é exigido, ali é *qual* é aceite.
    #[test]
    fn o_universo_e_obrigatorio_onde_conta_e_proibido_onde_nao_conta() {
        // (preset, universo VÁLIDO para este protocolo) — `None` = não usa universos.
        let casos: &[(&str, Option<u16>)] = &[
            ("esp32-poe-wled-ddp", None),
            ("esp32-devkit-wled-artnet", Some(0)),
            ("falcon-f16v3-sacn", Some(1)), // 1, não 0: E1.31 não define o zero
        ];
        for (preset, valido) in casos {
            let p = profile_by_name(preset).unwrap();
            let proto = OutputProtocol::from_profile(p.capabilities.protocol);
            assert_eq!(
                proto.usa_universos(),
                valido.is_some(),
                "{preset}: `usa_universos` tem de derivar da faixa"
            );
            let sem = OutputConfig::resolve(&p, "127.0.0.1", 8);

            match valido {
                Some(u) => {
                    let com = OutputConfig::resolve(&p, &format!("127.0.0.1@{u}"), 8);
                    assert!(com.is_ok(), "{preset}: com `@{u}` tem de passar: {:?}", com.err());
                    let e = sem.expect_err(&format!("{preset}: sem `@` tem de recusar"));
                    assert!(e.contains("exige o universo"), "{preset}: {e}");
                }
                None => {
                    assert!(sem.is_ok(), "{preset}: sem `@` tem de passar: {:?}", sem.err());
                    let e = OutputConfig::resolve(&p, "127.0.0.1@0", 8)
                        .expect_err(&format!("{preset}: com `@` tem de recusar"));
                    assert!(e.contains("ignora universos"), "{preset}: {e}");
                }
            }
        }
    }

    /// O universo declarado **chega ao `Alvo`**, e nós diferentes podem levar universos
    /// diferentes — que é o que torna as duas convenções (WLED e xLights) exprimíveis.
    #[test]
    fn cada_alvo_leva_o_universo_que_foi_declarado() {
        let p = profile_by_name("esp32-devkit-wled-artnet").unwrap();
        let specs = ["10.0.0.1@0".to_string(), "10.0.0.2@28".to_string()];
        // 1600 px enchem o primeiro nó (max 1500) e sobram 100 para o segundo. Com um total
        // pequeno o segundo alvo ficaria sem píxeis e a recusa viria daí — o teste passaria a
        // medir a repartição em vez do universo.
        let cfg = OutputConfig::resolve_muitos(&p, &specs, 1600).expect("resolver");
        assert_eq!(
            cfg.alvos.iter().map(|a| a.first_universe).collect::<Vec<_>>(),
            vec![0, 28],
            "o universo é por alvo; um valor global nao conseguiria exprimir isto"
        );
    }

    /// IPv6 **entre colchetes**, com e sem porta, com o universo colado.
    #[test]
    fn ipv6_entre_colchetes_e_aceite_com_universo() {
        let p = profile_by_name("esp32-devkit-wled-artnet").unwrap();
        let cfg = OutputConfig::resolve(&p, "[::1]:6454@3", 8).expect("com porta");
        assert_eq!(cfg.primeiro().first_universe, 3);
        assert!(cfg.primeiro().addr.is_ipv6());
        // Sem porta: cai na porta do protocolo, e o `@` continua a ser lido.
        let cfg = OutputConfig::resolve(&p, "[::1]@9", 8).expect("sem porta");
        assert_eq!(cfg.primeiro().addr.port(), ARTNET_PORT);
        assert_eq!(cfg.primeiro().first_universe, 9);
    }

    #[test]
    fn resolve_recusa_o_que_esta_errado() {
        let perfil = profile_by_name("esp32-poe-wled-ddp").unwrap();
        for s in [
            "xyz://127.0.0.1",
            "artnet://127.0.0.1",
            "nao-e-ip",
            "ddp://",
            "",
            // ADR-0029 §7: o DDP endereça por byte, logo `@` é erro e não decoração.
            "127.0.0.1@0",
            "127.0.0.1:4048@7",
            // Universo que não é número.
            "127.0.0.1@abc",
        ] {
            assert!(OutputConfig::resolve(&perfil, s, 10).is_err(), "devia recusar: {s}");
        }
        // `127.0.0.1` **sem esquema** é agora a forma canónica: o protocolo vem do profile.
        assert!(OutputConfig::resolve(&perfil, "127.0.0.1", 10).is_ok());
        assert!(
            OutputConfig::resolve(&perfil, "127.0.0.1", 0).is_err(),
            "0 pixels não faz sentido"
        );
        assert!(profile_by_name("nao-existe").is_err(), "preset inexistente é erro, não omissão");
    }

    #[test]
    fn aliases_de_protocolo() {
        assert_eq!(OutputProtocol::parse("art-net"), Some(OutputProtocol::ArtNet));
        assert_eq!(OutputProtocol::parse("E131"), Some(OutputProtocol::Sacn));
        assert_eq!(OutputProtocol::parse("DDP"), Some(OutputProtocol::Ddp));
        assert_eq!(OutputProtocol::parse("tcp"), None);
    }

    /// **Bytes reais no fio, nos três protocolos.** Não é mock: um socket UDP recebe.
    ///
    /// É este teste que responde a "o frame saiu do daemon" — separado de "o hardware
    /// recebeu", que exige rig e não pode ser afirmado aqui.
    #[test]
    fn os_tres_protocolos_poem_bytes_no_fio() {
        for proto in ["ddp", "artnet", "sacn"] {
            let (sock, addr) = recetor();
            let cfg = cfg_de(preset_de(proto), &addr.to_string(), 8);
            let om = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }.unwrap_or_else(|e| panic!("{proto}: {e}"));

            om.send(&frame(8, 200)).unwrap_or_else(|e| panic!("{proto}: {e:?}"));

            let mut buf = [0u8; 2048];
            let n = sock
                .recv(&mut buf)
                .unwrap_or_else(|e| panic!("{proto}: nada chegou ao fio: {e}"));
            assert!(n > 0, "{proto}: datagrama vazio");
            assert_eq!(om.stats().frames(), 1, "{proto}: frame contado");
            assert_eq!(om.stats().errors(), 0, "{proto}: sem erros");
        }
    }

    /// O primeiro byte de cada protocolo é diferente — prova que a seleção por configuração
    /// escolhe mesmo caminhos distintos, e não o mesmo três vezes.
    #[test]
    fn a_configuracao_escolhe_caminhos_realmente_diferentes() {
        let mut primeiros = Vec::new();
        for proto in ["ddp", "artnet", "sacn"] {
            let (sock, addr) = recetor();
            let cfg = cfg_de(preset_de(proto), &addr.to_string(), 8);
            let om = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }.unwrap();
            om.send(&frame(8, 128)).unwrap();
            let mut buf = [0u8; 2048];
            let n = sock.recv(&mut buf).unwrap();
            primeiros.push((proto, buf[..n.min(12)].to_vec()));
        }
        // Art-Net começa por "Art-Net\0"; sACN por 0x0010 + "ASC-E1.17"; DDP por flags.
        let artnet = &primeiros.iter().find(|(p, _)| *p == "artnet").unwrap().1;
        assert!(artnet.starts_with(b"Art-Net"), "cabeçalho Art-Net: {artnet:?}");
        let sacn = &primeiros.iter().find(|(p, _)| *p == "sacn").unwrap().1;
        assert!(sacn.windows(3).any(|w| w == b"ASC"), "PID do E1.31: {sacn:?}");
        let ddp = &primeiros.iter().find(|(p, _)| *p == "ddp").unwrap().1;
        assert_ne!(&ddp[..7], b"Art-Net", "DDP não pode sair como Art-Net");
    }

    /// Erro de envio é **contado e devolvido** — nunca engolido.
    #[test]
    fn erro_de_envio_e_contado_e_devolvido() {
        // Porta 9 (discard) num endereço não roteável dá erro de envio em muitos sistemas;
        // onde não der, o teste continua válido porque afirma a COERÊNCIA dos contadores,
        // não que a falha aconteça.
        let cfg = cfg_de("esp32-poe-wled-ddp", "127.0.0.1:9", 8);
        let om = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }.unwrap();
        let r = om.send(&frame(8, 10));
        let (f, e) = (om.stats().frames(), om.stats().errors());
        assert_eq!(f + e, 1, "todo envio conta exatamente uma vez — nunca desaparece");
        assert_eq!(r.is_err(), e == 1, "o contador de erro casa com o Result devolvido");
    }

    #[test]
    fn contadores_acumulam_por_frame() {
        let (sock, addr) = recetor();
        let cfg = cfg_de("esp32-poe-wled-ddp", &addr.to_string(), 4);
        let om = { let prova = led_hal::SaidaAutorizada::so_loopback(&cfg.enderecos()).expect("alvos em loopback"); OutputManager::open(cfg, &prova) }.unwrap();
        for i in 0..5u8 {
            om.send(&frame(4, i)).unwrap();
        }
        assert_eq!(om.stats().frames(), 5);
        let mut buf = [0u8; 2048];
        for _ in 0..5 {
            assert!(sock.recv(&mut buf).is_ok(), "os 5 datagramas têm de chegar");
        }
    }

    // ── TD-040: o ponto de efeito do ADR-0005 ──────────────────────────────────────────────────────────

    /// Uma saída com estes alvos, pelo preset do protocolo (a fatia repartida em partes iguais).
    fn saida_com(proto: &str, alvos: &[SocketAddr]) -> OutputConfig {
        let mut cfg = cfg_de(preset_de(proto), &alvos[0].to_string(), 8);
        let base = cfg.alvos[0];
        let por = 8 / alvos.len();
        cfg.alvos = alvos
            .iter()
            .enumerate()
            .map(|(i, a)| Alvo { addr: *a, pixel_offset: (i * por) as u32, pixel_count: por, ..base })
            .collect();
        cfg
    }

    /// **TD-040 — o required_test do fecho (Q9): a saída só abre os alvos que a prova cobre.**
    /// Prova {vazia, subconjunto, igual, superconjunto, disjunta} × saída {1 alvo, 2 alvos, 3 alvos} × protocolo
    /// {ddp, artnet, sacn}. O esperado está escrito à mão por tipo de prova: só «igual» e «superconjunto» abrem. Uma
    /// recusa é `PermissionDenied` antes de qualquer socket e nomeia o alvo; nada chega aos recetores. Uma abertura
    /// põe bytes no fio do recetor em loopback. Só loopback, com recetores locais (regra do proprietário, 2026-12-05;
    /// accept v4 adenda 1 §2).
    #[test]
    fn a_saida_so_abre_os_alvos_que_a_prova_cobre() {
        use std::sync::Arc;
        // A prova para alvos de rede vem da guarda (sonda injetada a medir «sem WiFi»): só o led-hal a emite.
        let guarda = led_hal::WifiBlockGuard::com_comandos(Arc::new(|| Ok("Hardware Port: Ethernet\nDevice: en1\n".into())), Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))));
        let emitir = |alvos: &[SocketAddr]| guarda.autorizar(alvos).em_partes().1.expect("a guarda injetada mede sem WiFi");
        // (tipo de prova, abre?) — escrito à mão
        let tipos: [(&str, bool); 5] =
            [("vazia", false), ("subconjunto", false), ("igual", true), ("superconjunto", true), ("disjunta", false)];
        let mut casos = 0;
        for proto in ["ddp", "artnet", "sacn"] {
            for saida in ["1 alvo", "2 alvos", "3 alvos"] {
                for (tipo, abre) in tipos {
                    let (r1, a1) = recetor();
                    let (_r2, a2) = recetor();
                    let (_r3, a3) = recetor();
                    let (_r4, fora) = recetor();
                    r1.set_read_timeout(Some(std::time::Duration::from_millis(if abre { 2000 } else { 100 }))).unwrap();
                    let alvos: Vec<SocketAddr> = match saida {
                        "1 alvo" => vec![a1],
                        "2 alvos" => vec![a1, a2],
                        _ => vec![a1, a2, a3],
                    };
                    let cobertos: Vec<SocketAddr> = match tipo {
                        "vazia" => vec![],
                        // o último alvo fica de fora (com 1 alvo, é a prova vazia)
                        "subconjunto" => alvos[..alvos.len() - 1].to_vec(),
                        "igual" => alvos.clone(),
                        "superconjunto" => [alvos.clone(), vec![fora]].concat(),
                        _ => vec![fora],
                    };
                    let prova = emitir(&cobertos);
                    let caso = format!("{proto} · {saida} · prova {tipo}");
                    match OutputManager::open(saida_com(proto, &alvos), &prova) {
                        Ok(om) => {
                            assert!(abre, "{caso}: abriu sem a prova cobrir todos os alvos");
                            om.send(&frame(8, 200)).unwrap_or_else(|e| panic!("{caso}: {e:?}"));
                            let mut buf = [0u8; 2048];
                            let n = r1.recv(&mut buf).unwrap_or_else(|e| panic!("{caso}: nada chegou ao recetor: {e}"));
                            assert!(n > 0, "{caso}");
                        }
                        Err(e) => {
                            assert!(!abre, "{caso}: recusou com a prova a cobrir todos os alvos: {e}");
                            assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "{caso}: {e}");
                            let primeiro = alvos.iter().find(|a| !cobertos.contains(a)).unwrap();
                            assert!(e.to_string().contains(&primeiro.to_string()), "{caso}: a recusa nomeia {primeiro}: {e}");
                            let mut buf = [0u8; 2048];
                            assert!(r1.recv(&mut buf).is_err(), "{caso}: nada pode chegar ao recetor");
                        }
                    }
                    casos += 1;
                }
            }
        }
        assert_eq!(casos, 3 * 3 * 5, "3 protocolos × 3 saídas × 5 provas");
    }

    // ── TD-040 adenda 4 (A2): a cobertura também para alvos de REDE ────────────────────────────────────────
    //
    // A ronda 1 do Gauntlet G2 mostrou (M7) que o required_test acima, só com alvos em loopback, ficava verde com a
    // cobertura desligada para alvos de rede. Os dois testes abaixo fecham isso SEM tráfego: o predicado é puro, e no
    // `open` a recusa vem antes de qualquer socket (nada é enviado; os únicos sockets são recetores em loopback).
    // Os alvos de rede são de documentação, RFC 5737: TEST-NET-2 (198.51.100.0/24) e TEST-NET-3 (203.0.113.0/24) —
    // nunca pertencem a um rig, e o TEST-NET-1 continua exclusivo do sonda_de_rede.rs (accept v4 adenda 1 §2).

    fn rede(porta: u16) -> SocketAddr {
        SocketAddr::from(([198, 51, 100, 10], porta))
    }

    fn rede_b() -> SocketAddr {
        SocketAddr::from(([203, 0, 113, 5], 4048))
    }

    /// A prova para alvos de rede vem da guarda (sonda injetada a medir «sem WiFi»): só o led-hal a emite.
    fn prova_para(alvos: &[SocketAddr]) -> SaidaAutorizada {
        use std::sync::Arc;
        if let Some(p) = SaidaAutorizada::so_loopback(alvos) {
            return p;
        }
        let guarda = led_hal::WifiBlockGuard::com_comandos(Arc::new(|| Ok("Hardware Port: Ethernet\nDevice: en1\n".into())), Arc::new(|_: &str| Some((true, "\tstatus: active\n\ttype: Ethernet\n".into()))));
        guarda.autorizar(alvos).em_partes().1.expect("a guarda injetada mede sem WiFi")
    }

    /// **TD-040 adenda 4 (A2) — o predicado puro, por tabela, com alvos de rede.** Escrito à mão: (alvos do palco,
    /// alvos da prova, o primeiro não coberto esperado).
    #[test]
    fn primeiro_nao_coberto_por_tabela_com_alvos_de_rede() {
        let lo1: SocketAddr = "127.0.0.1:41001".parse().unwrap();
        let lo2: SocketAddr = "127.0.0.1:41002".parse().unwrap();
        // (caso, palco, cobertos, o primeiro não coberto esperado)
        type Caso = (&'static str, Vec<SocketAddr>, Vec<SocketAddr>, Option<SocketAddr>);
        let tabela: Vec<Caso> = vec![
            ("loopback coberto", vec![lo1], vec![lo1], None),
            ("misto, prova só do loopback", vec![lo1, rede(4048)], vec![lo1], Some(rede(4048))),
            ("misto, a rede primeiro", vec![rede(4048), lo1], vec![lo1], Some(rede(4048))),
            ("só rede, prova só do loopback", vec![rede(4048)], vec![lo1], Some(rede(4048))),
            ("rede, prova de outra porta", vec![rede(4048)], vec![rede(4049)], Some(rede(4048))),
            ("rede coberta", vec![rede(4048)], vec![rede(4048)], None),
            ("rede coberta e outra rede não", vec![rede(4048), rede_b()], vec![rede(4048)], Some(rede_b())),
            ("o último de três", vec![lo1, rede(4048), rede_b()], vec![lo1, rede(4048)], Some(rede_b())),
            ("loopback de outra porta", vec![lo1, lo2], vec![lo1], Some(lo2)),
        ];
        for (caso, palco, cobertos, esperado) in tabela {
            let cfg = saida_com("ddp", &palco);
            let prova = prova_para(&cobertos);
            let visto = primeiro_nao_coberto(&cfg.alvos, &prova).map(|a| a.addr);
            assert_eq!(visto, esperado, "{caso}");
        }
    }

    /// **TD-040 adenda 4 (A2) — o 2.º required_test: o `open` recusa alvos de rede que a prova não cobre**, nos três
    /// protocolos, antes de qualquer socket. Nada é enviado: o recetor em loopback do palco misto não recebe nada.
    #[test]
    fn a_saida_recusa_alvos_de_rede_que_a_prova_nao_cobre() {
        let mut casos = 0;
        for proto in ["ddp", "artnet", "sacn"] {
            let (r_lo, lo) = recetor();
            let (_r_lo2, lo2) = recetor();
            r_lo.set_read_timeout(Some(std::time::Duration::from_millis(100))).unwrap();
            // (caso, palco, cobertos, alvo que a recusa tem de nomear)
            let recusas: [(&str, Vec<SocketAddr>, Vec<SocketAddr>, SocketAddr); 5] = [
                ("misto, prova só do loopback", vec![lo, rede(4048)], vec![lo], rede(4048)),
                ("só rede, prova só do loopback", vec![rede(4048)], vec![lo], rede(4048)),
                ("rede, prova de outra porta", vec![rede(4048)], vec![rede(4049)], rede(4048)),
                ("duas redes, prova de uma", vec![rede(4048), rede_b()], vec![rede(4048)], rede_b()),
                ("dois loopback, prova de um", vec![lo, lo2], vec![lo], lo2),
            ];
            for (caso, palco, cobertos, nomeado) in recusas {
                let caso = format!("{proto} · {caso}");
                match OutputManager::open(saida_com(proto, &palco), &prova_para(&cobertos)) {
                    Ok(_) => panic!("{caso}: abriu com um alvo que a prova não cobre"),
                    Err(e) => {
                        assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "{caso}: {e}");
                        assert!(e.to_string().contains(&nomeado.to_string()), "{caso}: a recusa nomeia {nomeado}: {e}");
                    }
                }
                let mut buf = [0u8; 2048];
                assert!(r_lo.recv(&mut buf).is_err(), "{caso}: nada pode chegar ao recetor");
                casos += 1;
            }
            // positivo: com a prova a cobrir o alvo (loopback), abre e o frame chega
            r_lo.set_read_timeout(Some(std::time::Duration::from_millis(2000))).unwrap();
            let om = OutputManager::open(saida_com(proto, &[lo]), &prova_para(&[lo]))
                .unwrap_or_else(|e| panic!("{proto}: recusou com a prova a cobrir o alvo: {e}"));
            om.send(&frame(8, 200)).unwrap_or_else(|e| panic!("{proto}: {e:?}"));
            let mut buf = [0u8; 2048];
            assert!(r_lo.recv(&mut buf).unwrap_or_else(|e| panic!("{proto}: nada chegou: {e}")) > 0);
            casos += 1;
        }
        assert_eq!(casos, 3 * 6, "3 protocolos × (5 recusas + 1 abertura)");
    }

    // ── Q5: as primitivas de saída só no `OutputManager::open`, e a cobertura antes delas ───────────────
    //
    // TD-040, accept v3: a lista de primitivas deixou de ser escrita à mão (o P2 da F5 abriu um `DdpBackend`
    // que a lista de 4 nomes não via). É DERIVADA do fonte de produção do led-protocols e do led-player:
    // um item público que menciona um tipo de socket, ou outra primitiva, é primitiva — por ponto fixo.

    use quote::ToTokens;
    use std::collections::{BTreeMap, BTreeSet};

    fn tokens(t: &impl ToTokens) -> String {
        t.to_token_stream().to_string()
    }

    fn e_cfg_test(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            let t = tokens(&a.meta);
            a.path().is_ident("cfg") && (t == "cfg (test)" || t.starts_with("cfg (all (test ,"))
        })
    }

    /// Os identificadores de um texto de tokens — é assim que se lê o interior de uma macro, que o `syn`
    /// não analisa (a P1 da F5: o construtor dentro de `vec![…]`).
    fn palavras(s: &str) -> impl Iterator<Item = String> + '_ {
        s.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).map(String::from)
    }

    /// Os tipos de socket do sistema: a semente da derivação.
    const SEMENTES: [&str; 4] = ["UdpSocket", "TcpStream", "TcpListener", "socket2"];

    /// Todos os identificadores de um item, incluindo os de dentro das macros. Os comentários de
    /// documentação não entram (são literais, não identificadores).
    #[derive(Default)]
    struct Idents(BTreeSet<String>);

    impl<'ast> syn::visit::Visit<'ast> for Idents {
        fn visit_ident(&mut self, i: &'ast syn::Ident) {
            self.0.insert(i.to_string());
        }
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            syn::visit::visit_macro(self, m);
            self.0.extend(palavras(&m.tokens.to_string()));
        }
    }

    /// Um item de produção do crate de saída: se é público, o que menciona e que traits do crate implementa.
    #[derive(Default)]
    struct Entrada {
        publico: bool,
        idents: BTreeSet<String>,
        implementa: BTreeSet<String>,
    }

    /// As entradas de um ficheiro, fora de `#[cfg(test)]`. Os `impl` juntam-se ao tipo (os métodos são dele).
    fn entradas(itens: &[syn::Item], mapa: &mut BTreeMap<String, Entrada>) {
        use syn::visit::Visit;
        for it in itens {
            let mut v = Idents::default();
            let publico = |vis: &syn::Visibility| matches!(vis, syn::Visibility::Public(_));
            let (nome, e_publico, implementa) = match it {
                syn::Item::Struct(s) if !e_cfg_test(&s.attrs) => {
                    v.visit_item_struct(s);
                    (s.ident.to_string(), publico(&s.vis), None)
                }
                syn::Item::Enum(e) if !e_cfg_test(&e.attrs) => {
                    v.visit_item_enum(e);
                    (e.ident.to_string(), publico(&e.vis), None)
                }
                syn::Item::Fn(f) if !e_cfg_test(&f.attrs) => {
                    v.visit_item_fn(f);
                    (f.sig.ident.to_string(), publico(&f.vis), None)
                }
                syn::Item::Trait(t) if !e_cfg_test(&t.attrs) => {
                    v.visit_item_trait(t);
                    (t.ident.to_string(), publico(&t.vis), None)
                }
                syn::Item::Impl(i) if !e_cfg_test(&i.attrs) => {
                    let syn::Type::Path(p) = &*i.self_ty else { continue };
                    v.visit_item_impl(i);
                    let tr = i.trait_.as_ref().map(|(_, t, _)| t.segments.last().unwrap().ident.to_string());
                    (p.path.segments.last().unwrap().ident.to_string(), false, tr)
                }
                syn::Item::Mod(m) if !e_cfg_test(&m.attrs) => {
                    if let Some((_, dentro)) = &m.content { entradas(dentro, mapa) }
                    continue;
                }
                _ => continue,
            };
            let e = mapa.entry(nome).or_default();
            e.publico |= e_publico;
            e.idents.extend(v.0);
            e.implementa.extend(implementa);
        }
    }

    /// Ponto fixo: um item é primitiva se menciona uma semente ou uma primitiva; um trait do crate é
    /// primitiva se uma primitiva o implementa. Devolve só os públicos (os que o daemon pode nomear).
    fn derivar(mapa: &BTreeMap<String, Entrada>, sementes: &BTreeSet<String>) -> BTreeSet<String> {
        let mut prim = BTreeSet::new();
        loop {
            let antes = prim.len();
            for (nome, e) in mapa {
                if e.idents.iter().any(|i| i != nome && (sementes.contains(i) || prim.contains(i))) {
                    prim.insert(nome.clone());
                    prim.extend(e.implementa.iter().filter(|t| mapa.contains_key(*t)).cloned());
                }
            }
            if prim.len() == antes { break }
        }
        prim.retain(|n| mapa[n].publico);
        prim
    }

    fn fontes(dir: &std::path::Path, excluir: &[&str]) -> Vec<(String, syn::File)> {
        fn andar(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { andar(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
            }
        }
        let mut ps = Vec::new();
        andar(dir, &mut ps);
        ps.sort();
        ps.iter()
            .map(|p| (p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"), p))
            .filter(|(nome, _)| !excluir.contains(&nome.as_str()))
            .map(|(nome, p)| (nome, syn::parse_file(&std::fs::read_to_string(p).unwrap().replace("\r\n", "\n")).unwrap()))
            .collect()
    }

    fn derivar_de(ficheiros: &[syn::File], sementes: &BTreeSet<String>) -> BTreeSet<String> {
        let mut mapa = BTreeMap::new();
        for f in ficheiros { entradas(&f.items, &mut mapa) }
        derivar(&mapa, sementes)
    }

    /// As primitivas de saída: as do led-protocols, e as do led-player (lib) que as usam.
    fn primitivas_derivadas() -> BTreeSet<String> {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sementes: BTreeSet<String> = SEMENTES.iter().map(|s| s.to_string()).collect();
        let protocolos = fontes(&crates.join("led-protocols/src"), &[]);
        assert!(protocolos.len() >= 8, "premissa: leu o led-protocols ({})", protocolos.len());
        let mut prim = derivar_de(&protocolos.into_iter().map(|(_, f)| f).collect::<Vec<_>>(), &sementes);
        let player = fontes(&crates.join("led-player/src"), &["main.rs"]);
        assert!(!player.is_empty(), "premissa: leu o led-player");
        let mais = derivar_de(&player.into_iter().map(|(_, f)| f).collect::<Vec<_>>(), &sementes.union(&prim).cloned().collect());
        prim.extend(mais);
        prim
    }

    struct Primitivas {
        nomes: BTreeSet<String>,
        contexto: Vec<String>,
        /// (contexto `Tipo::fn` ou `fn`, caminho) de cada uso de uma primitiva em produção.
        usos: Vec<(String, String)>,
    }

    impl Primitivas {
        fn registar(&mut self, caminho: String) {
            self.usos.push((self.contexto.last().cloned().unwrap_or_else(|| "<item>".into()), caminho));
        }
    }

    impl<'ast> syn::visit::Visit<'ast> for Primitivas {
        fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
            if !e_cfg_test(&m.attrs) { syn::visit::visit_item_mod(self, m); }
        }
        fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
            self.contexto.push(tokens(&i.self_ty).replace(' ', ""));
            syn::visit::visit_item_impl(self, i);
            self.contexto.pop();
        }
        fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
            let tipo = self.contexto.last().cloned().unwrap_or_default();
            self.contexto.push(format!("{tipo}::{}", f.sig.ident));
            syn::visit::visit_impl_item_fn(self, f);
            self.contexto.pop();
        }
        fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
            if e_cfg_test(&f.attrs) { return; }
            self.contexto.push(f.sig.ident.to_string());
            syn::visit::visit_item_fn(self, f);
            self.contexto.pop();
        }
        fn visit_path(&mut self, p: &'ast syn::Path) {
            let segs: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
            if segs.iter().any(|s| self.nomes.contains(s)) || segs.windows(2).any(|w| w[0] == "UdpSocket" && w[1] == "bind") {
                self.registar(segs.join("::"));
            }
            syn::visit::visit_path(self, p);
        }
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            syn::visit::visit_macro(self, m);
            let dentro: Vec<String> = palavras(&m.tokens.to_string()).filter(|w| self.nomes.contains(w)).collect();
            for w in dentro { self.registar(format!("{}!{{{w}}}", tokens(&m.path).replace(' ', ""))) }
        }
        fn visit_use_name(&mut self, n: &'ast syn::UseName) {
            if self.nomes.contains(&n.ident.to_string()) { self.usos.push(("use".into(), n.ident.to_string())) }
        }
        fn visit_use_rename(&mut self, r: &'ast syn::UseRename) {
            if self.nomes.contains(&r.ident.to_string()) {
                self.usos.push(("use".into(), format!("{} as {}", r.ident, r.rename)));
            }
        }
    }

    /// O que é permitido: qualquer primitiva no `OutputManager::open` (output.rs); a descoberta ArtPoll do
    /// pré-voo (`ArtPollPresence::probe` → `discover_controllers`, fora do âmbito pela accept-v2 §3.3); e o
    /// socket do ArtPoll do hwcheck (não é saída de show). Mais nada, em nenhum ficheiro de produção do crate.
    fn verificar_primitivas(nomes: &BTreeSet<String>, ficheiro: &str, f: &syn::File) {
        use syn::visit::Visit;
        let mut v = Primitivas { nomes: nomes.clone(), contexto: Vec::new(), usos: Vec::new() };
        v.visit_file(f);
        let fora: Vec<&(String, String)> = v
            .usos
            .iter()
            .filter(|(ctx, caminho)| {
                let no_open = ficheiro == "output.rs" && ctx == "OutputManager::open";
                let descoberta = ficheiro == "preflight.rs"
                    && ctx == "ArtPollPresence::probe"
                    && caminho == "led_protocols::discover_controllers";
                let artpoll = ficheiro == "bin/lumyx-hwcheck.rs" && ctx == "medir_artpoll" && caminho == "UdpSocket::bind";
                !(no_open || descoberta || artpoll)
            })
            .collect();
        assert!(fora.is_empty(), "{ficheiro}: primitiva de saída fora do OutputManager::open (Q5): {fora:?}");
    }

    /// No `OutputManager::open`, a verificação de cobertura (`cobre`) vem ANTES da primeira primitiva.
    fn verificar_cobertura_primeiro(nomes: &BTreeSet<String>, f: &syn::File) {
        let mut corpo = None;
        for it in &f.items {
            if let syn::Item::Impl(i) = it {
                if tokens(&i.self_ty) == "OutputManager" {
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(x) = ii {
                            if x.sig.ident == "open" { corpo = Some(tokens(&x.block)); }
                        }
                    }
                }
            }
        }
        let w: Vec<String> = palavras(&corpo.expect("OutputManager::open existe")).collect();
        // TD-040 adenda 4 (P-a): a recusa por proveniência (`de_sonda_injetada` com `cfg!(test)`) é a 1.ª coisa do open.
        let prov = w.iter().position(|x| x == "de_sonda_injetada").expect("o open recusa a prova de sonda injetada");
        assert!(
            w[prov..].iter().take(12).any(|x| x == "cfg") && w[prov..].iter().take(12).any(|x| x == "test"),
            "a recusa por proveniência é condicionada a cfg!(test): {:?}",
            &w[prov..(prov + 12).min(w.len())]
        );
        // TD-040 adenda 4 (A2): a cobertura é o predicado puro `primeiro_nao_coberto` (que procura em todos os alvos com
        // `cobre`) ou um `cobre` direto.
        let cobre = w.iter().position(|x| x == "cobre" || x == "primeiro_nao_coberto").expect("o open verifica a cobertura");
        assert!(prov < cobre, "a recusa por proveniência vem antes da cobertura");
        if w[cobre] == "primeiro_nao_coberto" {
            let predicado = f.items.iter().find_map(|it| match it {
                syn::Item::Fn(x) if x.sig.ident == "primeiro_nao_coberto" => Some(tokens(&x.block)),
                _ => None,
            });
            let p: Vec<String> = palavras(&predicado.expect("o predicado primeiro_nao_coberto existe no módulo")).collect();
            assert!(
                p.iter().any(|x| x == "find") && p.iter().any(|x| x == "cobre") && p.iter().any(|x| x == "alvos"),
                "o predicado primeiro_nao_coberto tem de procurar em TODOS os alvos o que a prova não cobre: {p:?}"
            );
        }
        let primeiro = w.iter().position(|x| nomes.contains(x)).expect("o open constrói as saídas");
        assert!(cobre < primeiro, "a cobertura tem de vir antes da primeira primitiva (TD-040): {}", w[primeiro]);
        assert!(
            w[..primeiro].windows(2).any(|p| p[0] == "return" && p[1] == "Err"),
            "um alvo não coberto devolve erro antes de construir"
        );
    }

    // ── TD-040 adenda 5 (P-b): a recusa por proveniência tem a FORMA EXATA ──────────────────────────────────
    //
    // A ronda G2 sobre a8b05c3 (2026-12-09) achou A2o: `if prova.de_sonda_injetada() && !cfg!(test) &&
    // cfg!(debug_assertions)` deixava um build release abrir a saída com a prova de uma sonda injetada, e o estrutural da
    // adenda 4 (que procurava as palavras) continuava verde. A 1.ª instrução do `open` tem de ser, token a token:
    //   if prova.de_sonda_injetada() && !cfg!(test) { return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, …)); }
    // sem `else`, com um só `return Err(…PermissionDenied…)` no bloco.

    fn verificar_recusa_exata(f: &syn::File) {
        let mut open = None;
        for it in &f.items {
            if let syn::Item::Impl(i) = it {
                if tokens(&i.self_ty) == "OutputManager" {
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(x) = ii {
                            if x.sig.ident == "open" { assert!(open.is_none(), "dois open"); open = Some(x.block.clone()); }
                        }
                    }
                }
            }
        }
        let open = open.expect("OutputManager::open existe");
        let primeira = open.stmts.first().expect("o open tem instruções");
        let syn::Stmt::Expr(syn::Expr::If(se), _) = primeira else {
            panic!("a 1.ª instrução do open é o `if` da recusa por proveniência: {}", tokens(primeira))
        };
        let aceite = tokens(&syn::parse_str::<syn::Expr>("prova.de_sonda_injetada() && !cfg!(test)").unwrap());
        assert_eq!(tokens(&se.cond), aceite, "a condição da recusa é exatamente a aceite (A2o)");
        assert!(se.else_branch.is_none(), "a recusa não tem else");
        assert_eq!(se.then_branch.stmts.len(), 1, "o bloco da recusa tem uma só instrução");
        let corpo = tokens(&se.then_branch.stmts[0]);
        assert!(
            corpo.starts_with("return Err (std :: io :: Error :: new (std :: io :: ErrorKind :: PermissionDenied ,"),
            "a recusa devolve PermissionDenied: {corpo}"
        );
    }

    #[test]
    fn a_recusa_por_proveniencia_tem_a_forma_exata() {
        let src = include_str!("output.rs").replace("\r\n", "\n");
        let p = |s: &str| syn::parse_file(s).expect("parse");
        verificar_recusa_exata(&p(&src));
        let cond = "        if prova.de_sonda_injetada() && !cfg!(test) {\n";
        assert_eq!(src.matches(cond).count(), 1, "premissa: a condição aparece uma vez, no open");
        // KB-012: cada mutação do código de produção tem de reprovar.
        let iscas = [
            ("A2o debug_assertions", src.replacen(cond, "        if prova.de_sonda_injetada() && !cfg!(test) && cfg!(debug_assertions) {\n", 1)),
            // montado com concat!: o tests/sonda_de_rede.rs (a_flag_nao_vem_do_ambiente) reprova o texto da leitura do
            // ambiente no src, mesmo numa string.
            ("env da CI", src.replacen(cond, concat!("        if prova.de_sonda_injetada() && !cfg!(test) && std::en", "v::va", "r(\"GITHUB_ACTIONS\").is_ok() {\n"), 1)),
            ("feature", src.replacen(cond, "        if prova.de_sonda_injetada() && !cfg!(test) && !cfg!(feature = \"x\") {\n", 1)),
            ("ou em vez de e", src.replacen(cond, "        if prova.de_sonda_injetada() || !cfg!(test) {\n", 1)),
            ("instrução antes", src.replacen(cond, "        let _ = 0;\n        if prova.de_sonda_injetada() && !cfg!(test) {\n", 1)),
            ("cfg trocado", src.replacen(cond, "        if prova.de_sonda_injetada() && !cfg!(debug_assertions) {\n", 1)),
            ("Ok em vez de Err", src.replacen("            return Err(std::io::Error::new(\n                std::io::ErrorKind::PermissionDenied,\n                format!(\"prova de sonda injetada", "            return Ok(Self::sem_alvos()); #[allow(unreachable_code)] return Err(std::io::Error::new(\n                std::io::ErrorKind::PermissionDenied,\n                format!(\"prova de sonda injetada", 1)),
        ];
        for (nome, s) in iscas {
            assert_ne!(s, src, "premissa: a isca «{nome}» mudou o ficheiro");
            assert!(std::panic::catch_unwind(|| verificar_recusa_exata(&p(&s))).is_err(), "não visto: {nome}");
        }
    }

    #[test]
    fn as_primitivas_de_saida_so_abrem_no_output_manager_open_depois_da_cobertura() {
        let nomes = primitivas_derivadas();
        eprintln!("primitivas derivadas ({}): {nomes:?}", nomes.len());
        // Piso anti-vácuo: a derivação vê pelo menos o que a lista à mão via e o que lhe escapou (P2 da F5)...
        for n in [
            "DdpOutput", "ArtNetDevice", "SacnDevice", "DdpDevice", "bind_sender",
            "DdpBackend", "SacnBackend", "RouterDevice", "ParallelSender", "ProtocolBackend",
        ] {
            assert!(nomes.contains(n), "a derivação não viu {n}: {nomes:?}");
        }
        // ... e não é «tudo»: as funções puras de pacote não abrem sockets.
        for n in ["build_ddp_packet", "parse_ddp_packet", "build_art_poll", "parse_art_poll_reply", "HEARTBEAT_MS"] {
            assert!(!nomes.contains(n), "a derivação apanhou uma função pura: {n}");
        }

        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let ficheiros = fontes(&src, &[]);
        assert!(ficheiros.len() >= 10, "premissa: leu o src ({})", ficheiros.len());
        for (nome, f) in &ficheiros {
            verificar_primitivas(&nomes, nome, f);
        }
        verificar_cobertura_primeiro(&nomes, &syn::parse_file(&include_str!("output.rs").replace("\r\n", "\n")).unwrap());

        // controlo negativo dos detetores (KB-012)
        for (ficheiro, isca) in [
            ("run.rs", "fn f() { let _ = led_protocols::SacnDevice::unicast(1, a, c, \"x\"); }"),
            ("run.rs", "fn f() { let _ = led_player::DdpOutput::with_limits(a, 1, c, 1, 1); }"),
            ("run.rs", "use led_protocols::ArtNetDevice as Saida;"),
            ("run.rs", "use led_protocols::ParallelSender;"),
            ("stage.rs", "fn f() { let _ = led_protocols::bind_sender(None); }"),
            ("output.rs", "impl OutputManager { fn outra() { let _ = led_protocols::ArtNetDevice::unicast(1, a); } }"),
            ("bin/lumyx-hwcheck.rs", "fn medir_aceitacao() { let _ = std::net::UdpSocket::bind(a); }"),
            // o P2 da F5: um blackout de boa-fé que abre um `DdpBackend` fora do open
            (
                "output.rs",
                "impl OutputConfig { pub fn apagar_o_rig(&self) { for alvo in &self.alvos { let b = led_protocols::DdpBackend::new(alvo.addr, alvo.pixel_offset); } } }",
            ),
            // a P1 da F5: o construtor dentro de uma macro
            ("run.rs", "fn f() { let v = vec![led_protocols::ArtNetDevice::unicast(1, a)]; }"),
            // a exceção da descoberta é exata: outro chamador, ou outra primitiva no mesmo, reprova
            ("preflight.rs", "impl X for ArtPollPresence { fn outra() { let _ = led_protocols::discover_controllers(a, t); } }"),
            ("preflight.rs", "impl X for ArtPollPresence { fn probe() { let _ = led_protocols::poll_conflicts(a, t); } }"),
        ] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_primitivas(&nomes, ficheiro, &f)).is_err(), "não visto: {ficheiro}: {isca}");
        }

        // Uma primitiva NOVA no crate de saída é apanhada sem tocar neste teste: deriva-se de um fonte fictício.
        let ficticio = syn::parse_file(
            "pub struct NovaSaida { s: std::net::UdpSocket }
             impl NovaSaida { pub fn abrir() -> Self { todo!() } }
             pub fn embrulho() -> NovaSaida { NovaSaida::abrir() }
             pub fn pura(x: u8) -> u8 { x }
             struct Privada { s: UdpSocket }",
        )
        .unwrap();
        let sementes: BTreeSet<String> = SEMENTES.iter().map(|s| s.to_string()).collect();
        let novas = derivar_de(&[ficticio], &sementes);
        assert_eq!(novas, ["NovaSaida", "embrulho"].iter().map(|s| s.to_string()).collect(), "derivação do fonte fictício");
        for isca in ["fn f() { let _ = led_protocols::embrulho(); }", "fn f() { let _ = led_protocols::NovaSaida::abrir(); }"] {
            let f = syn::parse_file(isca).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_primitivas(&novas, "run.rs", &f)).is_err(), "primitiva nova não vista: {isca}");
        }

        // TD-040 adenda 4 (P-a): cada isca tem a recusa por proveniência correta, para reprovar SÓ pela cobertura
        let prov = "if prova.de_sonda_injetada() && !cfg!(test) { return Err(e); }";
        let depois = syn::parse_file(&format!(
            "impl OutputManager {{ fn open() {{ {prov} let d = led_protocols::SacnDevice::unicast(1, a, c, \"x\"); if !prova.cobre(&a) {{ return Err(e); }} }} }}"
        ))
        .unwrap();
        assert!(std::panic::catch_unwind(|| verificar_cobertura_primeiro(&nomes, &depois)).is_err(), "cobertura depois do construtor não vista");
        // e a premissa: a mesma forma com a cobertura ANTES passa (a isca reprova pela ordem, não por outra razão)
        let antes = syn::parse_file(&format!(
            "impl OutputManager {{ fn open() {{ {prov} if !prova.cobre(&a) {{ return Err(e); }} let d = led_protocols::SacnDevice::unicast(1, a, c, \"x\"); }} }}"
        ))
        .unwrap();
        verificar_cobertura_primeiro(&nomes, &antes);
        // as iscas da recusa por proveniência: ausente, sem `cfg!(test)`, ou depois da cobertura
        for (caso, corpo) in [
            ("sem recusa", "if !prova.cobre(&a) { return Err(e); } let d = led_protocols::SacnDevice::unicast(1, a, c, \"x\");".to_string()),
            ("recusa sem cfg(test)", "if prova.de_sonda_injetada() { return Err(e); } if !prova.cobre(&a) { return Err(e); } let d = led_protocols::SacnDevice::unicast(1, a, c, \"x\");".to_string()),
            ("recusa depois da cobertura", format!("if !prova.cobre(&a) {{ return Err(e); }} {prov} let d = led_protocols::SacnDevice::unicast(1, a, c, \"x\");")),
        ] {
            let f = syn::parse_file(&format!("impl OutputManager {{ fn open() {{ {corpo} }} }}")).unwrap();
            assert!(std::panic::catch_unwind(|| verificar_cobertura_primeiro(&nomes, &f)).is_err(), "não visto: {caso}");
        }
    }

    // ── TD-040, accept v4: a classe fecha por ARQUITETURA ───────────────────────────────────────────────
    //
    // Os sockets e as primitivas de saída são `disallowed-types`/`disallowed-methods` do clippy (clippy.toml do
    // led-daemon-bin e do led-protocols). O compilador vê o interior das macros; o syn acima não (o P2b da F7, um
    // `UdpSocket::bind` dentro de `thread_local!{}`). Este gate fixa ONDE o lint pode ceder: cada atributo que nomeie
    // estes lints, ou os grupos que os contêm, nos dois crates é EXATAMENTE um dos autorizados. Os nomes montam-se
    // com `concat!` para este fonte não se contar a si próprio.

    const LT: &str = concat!("clippy::disallowed", "_types");
    const LM: &str = concat!("clippy::disallowed", "_methods");
    const AGULHAS: [&str; 4] =
        [concat!("disallowed", "_types"), concat!("disallowed", "_methods"), concat!("clippy", "::style"), concat!("clippy", "::all")];

    /// (ficheiro, forma, item) — o item só nos `expect`, que cedem num item e só nele.
    const CENSO_AUTORIZADO: [(&str, &str, &str); 67] = [
        // led-daemon-bin: os pontos autorizados (accept v4 §1)
        ("led-daemon-bin/src/output.rs", "expect-TM", "pub fn open"),
        ("led-daemon-bin/src/preflight.rs", "expect-M", "fn probe"),
        ("led-daemon-bin/src/bin/lumyx-hwcheck.rs", "expect-TM", "fn medir_artpoll"),
        ("led-daemon-bin/src/bin/lumyx-hwcheck.rs", "expect-TM", "fn ler_json_info"),
        // led-daemon-bin: as raízes e o «forbid onde der»
        ("led-daemon-bin/src/lib.rs", "deny-raiz", ""),
        ("led-daemon-bin/src/lib.rs", "allow-testes-da-lib", ""),
        ("led-daemon-bin/src/bin/lumyx-hwcheck.rs", "deny-raiz", ""),
        ("led-daemon-bin/src/main.rs", "forbid", ""),
        ("led-daemon-bin/src/bin/ledctl.rs", "forbid", ""),
        ("led-daemon-bin/src/hwcheck.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/inventory.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/journal.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/json.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/limits.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/loader.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/pacer.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/proto.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/run.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/server.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/source.rs", "forbid-fora-dos-testes", ""),
        ("led-daemon-bin/src/stage.rs", "forbid-fora-dos-testes", ""),
        // led-daemon-bin: testes de integração (recetores em loopback)
        ("led-daemon-bin/tests/blackout.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/calibration_path.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/custo_do_fanout.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/custo_do_on_tick.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/discovery.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/e2e_output.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/estado_por_alvo.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/no_alloc_canal.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/pipeline.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/profile_validation.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/refresh_rate.rs", "allow-ficheiro-de-teste", ""),
        // TD-040 adenda 4 (A1): usa a sonda injetada (`com_comandos`), que é `disallowed-methods` no daemon
        ("led-daemon-bin/tests/sonda_de_rede.rs", "allow-ficheiro-de-teste", ""),
        // TD-040 adenda 4 (P-a): o teste negativo — prova injetada num artefacto de produção
        ("led-daemon-bin/tests/prova_injetada_recusada.rs", "allow-ficheiro-de-teste", ""),
        ("led-daemon-bin/tests/wled_driver.rs", "allow-ficheiro-de-teste", ""),
        // led-protocols: cada primitiva no sítio onde guarda, abre ou usa o socket
        ("led-protocols/src/artnet.rs", "expect-TM", "pub fn poll_conflicts"),
        ("led-protocols/src/artnet.rs", "expect-TM", "pub fn discover_controllers"),
        ("led-protocols/src/artnet.rs", "expect-T", "pub struct ArtNetDevice"),
        ("led-protocols/src/artnet.rs", "expect-M", "fn send_physical"),
        ("led-protocols/src/bind.rs", "expect-TM", "pub fn bind_sender"),
        ("led-protocols/src/ddp.rs", "expect-T", "pub struct DdpDevice"),
        ("led-protocols/src/ddp.rs", "expect-M", "pub fn bound"),
        ("led-protocols/src/ddp.rs", "expect-M", "pub fn send_pixels"),
        ("led-protocols/src/device.rs", "expect-T", "pub struct SacnDevice"),
        ("led-protocols/src/device.rs", "expect-T", "fn build"),
        ("led-protocols/src/device.rs", "expect-M", "fn send_physical"),
        ("led-protocols/src/router.rs", "expect-T", "pub struct SacnBackend"),
        ("led-protocols/src/router.rs", "expect-TM", "pub fn new"),
        ("led-protocols/src/router.rs", "expect-M", "fn send_universe"),
        ("led-protocols/src/router.rs", "expect-T", "pub struct DdpBackend"),
        ("led-protocols/src/router.rs", "expect-TM", "pub fn with_channels"),
        ("led-protocols/src/router.rs", "expect-M", "fn send_universe"),
        ("led-protocols/src/sender.rs", "expect-T", "use tokio::net::UdpSocket;"),
        ("led-protocols/src/sender.rs", "expect-T", "pub struct UniverseState"),
        ("led-protocols/src/sender.rs", "expect-TM", "pub async fn add_universe"),
        ("led-protocols/src/sender.rs", "expect-M", "async fn universe_task"),
        // led-protocols: as raízes, os módulos sem socket e os testes de integração
        ("led-protocols/src/lib.rs", "deny-raiz", ""),
        ("led-protocols/src/lib.rs", "allow-testes-da-lib", ""),
        ("led-protocols/src/heartbeat.rs", "forbid-fora-dos-testes", ""),
        ("led-protocols/src/packet.rs", "forbid-fora-dos-testes", ""),
        ("led-protocols/src/pool.rs", "forbid-fora-dos-testes", ""),
        ("led-protocols/tests/artnet_conflict.rs", "allow-ficheiro-de-teste", ""),
        ("led-protocols/tests/bind_source.rs", "allow-ficheiro-de-teste", ""),
        ("led-protocols/tests/no_alloc.rs", "allow-ficheiro-de-teste", ""),
        ("led-protocols/tests/parallel_send.rs", "allow-ficheiro-de-teste", ""),
        ("led-protocols/tests/sacn_multicast.rs", "allow-ficheiro-de-teste", ""),
        ("led-protocols/tests/sacn_wire.rs", "allow-ficheiro-de-teste", ""),
    ];

    /// Todos os ficheiros dos dois crates (nome relativo a `crates/`, texto se for `.rs`).
    fn ficheiros_dos_crates() -> Vec<(String, Option<String>)> {
        fn andar(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { andar(&p, out) } else { out.push(p) }
            }
        }
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut ps = Vec::new();
        for c in ["led-daemon-bin", "led-protocols"] { andar(&crates.join(c), &mut ps) }
        ps.sort();
        ps.iter()
            .map(|p| {
                let nome = p.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
                let texto = p.extension().is_some_and(|x| x == "rs").then(|| std::fs::read_to_string(p).unwrap());
                (nome, texto)
            })
            .collect()
    }

    /// Cada linha (fora de comentários `//`) que nomeie os lints, ou um grupo que os contém, classificada.
    /// Uma forma fora das cinco raízes e dos `#[expect(…, reason = "TD-040: …")]` é «OUTRO» — inclusive um
    /// atributo partido por linhas, um `allow` num item, um `cfg_attr` diferente.
    fn censo(ficheiros: &[(String, String)]) -> Vec<(String, &'static str, String)> {
        let raizes = [
            (format!("#![deny({LT}, {LM})]"), "deny-raiz"),
            (format!("#![cfg_attr(test, allow({LT}, {LM}))]"), "allow-testes-da-lib"),
            (format!("#![cfg_attr(not(test), forbid({LT}, {LM}))]"), "forbid-fora-dos-testes"),
            (format!("#![forbid({LT}, {LM})]"), "forbid"),
            (format!("#![allow({LT}, {LM})]"), "allow-ficheiro-de-teste"),
        ];
        let expects = [(format!("{LT}, {LM}"), "expect-TM"), (LT.to_string(), "expect-T"), (LM.to_string(), "expect-M")];
        let mut out = Vec::new();
        for (nome, texto) in ficheiros {
            let linhas: Vec<&str> = texto.lines().collect();
            for (i, l) in linhas.iter().enumerate() {
                let s = l.trim();
                if s.starts_with("//") || !(AGULHAS.iter().any(|a| s.contains(a)) || (s.starts_with('#') && s.contains("warnings"))) {
                    continue;
                }
                let expect = s
                    .strip_prefix("#[expect(")
                    .and_then(|r| r.split_once(", reason = \"TD-040: "))
                    .filter(|(_, fim)| fim.ends_with("\")]"))
                    .and_then(|(lints, _)| expects.iter().find(|(e, _)| e == lints));
                let (forma, item) = if let Some((_, f)) = raizes.iter().find(|(r, _)| r == s) {
                    (*f, String::new())
                } else if let Some((_, f)) = expect {
                    let item = linhas[i + 1..].iter().map(|l| l.trim()).find(|l| !l.starts_with('#') && !l.starts_with("//")).unwrap_or("");
                    (*f, item.split(['(', '{', '<']).next().unwrap().trim().to_string())
                } else {
                    ("OUTRO", s.to_string())
                };
                out.push((nome.clone(), forma, item));
            }
        }
        out.sort();
        out
    }

    fn verificar_censo(ficheiros: &[(String, String)]) {
        let mut falta: Vec<(String, &str, String)> =
            CENSO_AUTORIZADO.iter().map(|(f, t, i)| (f.to_string(), *t, i.to_string())).collect();
        let mut a_mais = Vec::new();
        for v in censo(ficheiros) {
            match falta.iter().position(|e| *e == v) {
                Some(k) => { falta.remove(k); }
                None => a_mais.push(v),
            }
        }
        assert!(a_mais.is_empty() && falta.is_empty(), "o lint cede fora do autorizado.\na mais: {a_mais:#?}\nem falta: {falta:#?}");
    }

    /// Nenhum fonte fora do `src/**/*.rs` e do `tests/*.rs` que o censo lê: sem `build.rs`, `include!` nem `#[path]`.
    fn verificar_fontes(ficheiros: &[(String, Option<String>)]) {
        for (nome, texto) in ficheiros {
            assert!(!nome.ends_with("/build.rs"), "build.rs em {nome}");
            assert!(!nome.ends_with(".clippy.toml"), "um .clippy.toml sobrepõe-se ao clippy.toml: {nome}");
            if nome.ends_with("Cargo.toml") {
                let t = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(nome)).unwrap();
                assert!(!t.contains("[lints"), "níveis de lint no {nome}");
            }
            for (i, l) in texto.iter().flat_map(|t| t.lines()).enumerate() {
                let s = l.trim();
                for agulha in [concat!("include", "!("), concat!("#[pa", "th"), concat!("#![pa", "th")] {
                    assert!(s.starts_with("//") || !s.contains(agulha), "{nome}:{}: {agulha}", i + 1);
                }
            }
        }
    }

    /// Os caminhos de cada lista de um clippy.toml: (disallowed-types, disallowed-methods).
    fn listas_do_clippy_toml(texto: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let (tipos, metodos) = texto.split_once("\ndisallowed-methods").expect("clippy.toml sem disallowed-methods");
        let caminhos = |s: &str| -> BTreeSet<String> {
            s.lines()
                .filter(|l| !l.trim_start().starts_with('#'))
                .filter_map(|l| l.split_once("path = \"").map(|(_, r)| r.split('"').next().unwrap().to_string()))
                .collect()
        };
        for l in texto.lines().filter(|l| l.contains("allow-invalid")) {
            assert!(l.contains("\"tokio::") || l.contains("\"socket2::"), "allow-invalid esconde um caminho errado: {l}");
        }
        (caminhos(tipos), caminhos(metodos))
    }

    /// A API das primitivas derivadas que o clippy.toml do daemon tem de nomear: os tipos, as fns livres e as fns
    /// associadas sem `self` dos `impl` inerentes — é pelo construtor que um alias `pub type X = T` é apanhado.
    /// Devolve (é tipo?, sufixo do caminho).
    fn api_das_primitivas(itens: &[syn::Item], nomes: &BTreeSet<String>, out: &mut BTreeSet<(bool, String)>) {
        let publico = |vis: &syn::Visibility| matches!(vis, syn::Visibility::Public(_));
        for it in itens {
            match it {
                syn::Item::Struct(s) if nomes.contains(&s.ident.to_string()) && !e_cfg_test(&s.attrs) => { out.insert((true, s.ident.to_string())); }
                syn::Item::Enum(e) if nomes.contains(&e.ident.to_string()) && !e_cfg_test(&e.attrs) => { out.insert((true, e.ident.to_string())); }
                syn::Item::Trait(t) if nomes.contains(&t.ident.to_string()) && !e_cfg_test(&t.attrs) => { out.insert((true, t.ident.to_string())); }
                syn::Item::Fn(f) if nomes.contains(&f.sig.ident.to_string()) && publico(&f.vis) && !e_cfg_test(&f.attrs) => {
                    out.insert((false, f.sig.ident.to_string()));
                }
                syn::Item::Impl(i) if i.trait_.is_none() && !e_cfg_test(&i.attrs) => {
                    let syn::Type::Path(p) = &*i.self_ty else { continue };
                    let tipo = p.path.segments.last().unwrap().ident.to_string();
                    if !nomes.contains(&tipo) { continue }
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(f) = ii {
                            if publico(&f.vis) && f.sig.receiver().is_none() { out.insert((false, format!("{tipo}::{}", f.sig.ident))); }
                        }
                    }
                }
                syn::Item::Mod(m) if !e_cfg_test(&m.attrs) => {
                    if let Some((_, dentro)) = &m.content { api_das_primitivas(dentro, nomes, out) }
                }
                _ => {}
            }
        }
    }

    /// O clippy.toml do daemon nomeia os sockets do sistema e TODA a API derivada; o do led-protocols, os sockets.
    fn verificar_clippy_toml(daemon: &str, protocolos: &str, exigida: &[(&str, BTreeSet<(bool, String)>)]) {
        let (dt, dm) = listas_do_clippy_toml(daemon);
        let (pt, pm) = listas_do_clippy_toml(protocolos);
        let sockets_t = ["std::net::UdpSocket", "std::net::TcpStream", "std::net::TcpListener", "socket2::Socket"];
        let sockets_m = [
            "std::net::UdpSocket::bind", "std::net::UdpSocket::connect", "std::net::UdpSocket::send", "std::net::UdpSocket::send_to",
            "std::net::TcpStream::connect", "std::net::TcpStream::connect_timeout", "std::net::TcpListener::bind",
        ];
        for (lista, t, m) in [("daemon", &dt, &dm), ("led-protocols", &pt, &pm)] {
            for s in sockets_t { assert!(t.contains(s), "clippy.toml do {lista} sem o tipo {s}") }
            for s in sockets_m { assert!(m.contains(s), "clippy.toml do {lista} sem o método {s}") }
        }
        // TD-040 adenda 4 (A1): os construtores da sonda injetada
        for s in ["led_hal::WifiBlockGuard::com_sysfs", "led_hal::WifiBlockGuard::com_comandos", "led_hal::WifiBlockGuard::nao_suportada"] {
            assert!(dm.contains(s), "clippy.toml do daemon sem o método {s} (sonda injetada)")
        }
        let s = "tokio::net::UdpSocket";
        assert!(pt.contains(s), "clippy.toml do led-protocols sem o tipo {s}");
        for s in ["tokio::net::UdpSocket::bind", "tokio::net::UdpSocket::send_to"] {
            assert!(pm.contains(s), "clippy.toml do led-protocols sem o método {s}")
        }
        for (crate_, api) in exigida {
            assert!(!api.is_empty(), "premissa: API derivada do {crate_}");
            for (e_tipo, sufixo) in api {
                let lista = if *e_tipo { &dt } else { &dm };
                assert!(
                    lista.iter().any(|c| c.starts_with(&format!("{crate_}::")) && c.ends_with(&format!("::{sufixo}"))),
                    "a primitiva {crate_}::…::{sufixo} não está no clippy.toml do daemon ({})",
                    if *e_tipo { "disallowed-types" } else { "disallowed-methods" }
                );
            }
        }
    }

    #[test]
    fn os_lints_de_saida_so_cedem_nos_pontos_autorizados() {
        let todos = ficheiros_dos_crates();
        let rs: Vec<(String, String)> = todos.iter().filter_map(|(n, t)| t.clone().map(|t| (n.clone(), t))).collect();
        assert!(rs.len() >= 50, "premissa: leu os dois crates ({})", rs.len());
        verificar_censo(&rs);
        verificar_fontes(&todos);

        // A API derivada pelo estrutural (por crate) — o clippy.toml tem de a conter toda.
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sementes: BTreeSet<String> = SEMENTES.iter().map(|s| s.to_string()).collect();
        let protocolos: Vec<syn::File> = fontes(&crates.join("led-protocols/src"), &[]).into_iter().map(|(_, f)| f).collect();
        let prim_p = derivar_de(&protocolos, &sementes);
        let player: Vec<syn::File> = fontes(&crates.join("led-player/src"), &["main.rs"]).into_iter().map(|(_, f)| f).collect();
        let prim_l = derivar_de(&player, &sementes.union(&prim_p).cloned().collect());
        let mut api_p = BTreeSet::new();
        for f in &protocolos { api_das_primitivas(&f.items, &prim_p, &mut api_p) }
        let mut api_l = BTreeSet::new();
        for f in &player { api_das_primitivas(&f.items, &prim_l, &mut api_l) }
        eprintln!("API exigida: led_protocols {api_p:?} · led_player {api_l:?}");
        for (e_tipo, s) in [(false, "ArtNetDevice::unicast"), (false, "DdpBackend::new"), (false, "poll_conflicts"), (true, "ProtocolBackend")] {
            assert!(api_p.contains(&(e_tipo, s.to_string())), "piso: a API derivada não tem {s}");
        }
        assert!(api_l.contains(&(false, "DdpOutput::with_limits".to_string())), "piso: a API derivada não tem DdpOutput::with_limits");
        let ler = |c: &str| std::fs::read_to_string(crates.join(c).join("clippy.toml")).unwrap();
        let (daemon, prot) = (ler("led-daemon-bin"), ler("led-protocols"));
        let exigida = [("led_protocols", api_p), ("led_player", api_l)];
        verificar_clippy_toml(&daemon, &prot, &exigida);

        // controlo negativo (KB-012): cada detetor reprova a sua isca
        let com = |nome: &str, texto: String| {
            let mut v = rs.clone();
            v.push((nome.to_string(), texto));
            v
        };
        for (nome, isca) in [
            ("led-daemon-bin/src/run.rs", format!("#[allow({LM})]\nfn apagar_o_rig() {{}}")),
            ("led-daemon-bin/src/run.rs", format!("#[expect({LT}, {LM}, reason = \"TD-040: blackout\")]\nfn apagar_o_rig() {{}}")),
            ("led-daemon-bin/src/output.rs", format!("#[expect({LT}, {LM}, reason = \"TD-040: outro\")]\npub fn open_sem_prova() {{}}")),
            ("led-daemon-bin/src/run.rs", format!("#[allow({})]\nfn f() {{}}", AGULHAS[2])),
            ("led-daemon-bin/src/run.rs", format!("#![allow({})]", AGULHAS[3])),
            ("led-daemon-bin/src/run.rs", "#![allow(warnings)]".to_string()),
            ("led-daemon-bin/src/run.rs", format!("#[allow(\n    {LM}\n)]\nfn f() {{}}")),
            ("led-daemon-bin/src/run.rs", format!("#![cfg_attr(not(windows), allow({LT}, {LM}))]")),
            ("led-protocols/src/apagador.rs", format!("#[expect({LT}, reason = \"TD-040: apagador\")]\npub struct Apagador")),
            ("led-protocols/src/apagador.rs", format!("#![allow({LT}, {LM})]")),
        ] {
            let v = com(nome, isca.clone());
            assert!(std::panic::catch_unwind(|| verificar_censo(&v)).is_err(), "não visto: {nome}: {isca}");
        }
        // ... e um autorizado em falta também reprova (o `expect` do open apagado)
        let sem_open: Vec<(String, String)> = rs
            .iter()
            .map(|(n, t)| (n.clone(), if n.ends_with("src/output.rs") { t.replacen("#[expect(", "#[cfg(any())] #[expect(", 1) } else { t.clone() }))
            .collect();
        assert!(std::panic::catch_unwind(|| verificar_censo(&sem_open)).is_err(), "expect do open em falta não visto");
        for isca in [concat!("include", "!(\"x.txt\");"), concat!("#[pa", "th = \"../../fora.rs\"] mod fora;")] {
            let v = vec![("led-daemon-bin/src/run.rs".to_string(), Some(isca.to_string()))];
            assert!(std::panic::catch_unwind(|| verificar_fontes(&v)).is_err(), "não visto: {isca}");
        }
        let v = vec![("led-daemon-bin/build.rs".to_string(), Some(String::new()))];
        assert!(std::panic::catch_unwind(|| verificar_fontes(&v)).is_err(), "build.rs não visto");
        // o clippy.toml: uma primitiva apagada, um construtor apagado, um allow-invalid numa primitiva
        for (de, para) in [
            ("{ path = \"led_protocols::DdpBackend\", reason = \"TD-040: primitiva de saída\" },", ""),
            ("{ path = \"led_protocols::ArtNetDevice::unicast\", reason = \"TD-040: primitiva de saída\" },", ""),
            ("{ path = \"led_player::DdpOutput::with_limits\", reason = \"TD-040: primitiva de saída\" },", ""),
            ("{ path = \"std::net::UdpSocket::send_to\", reason = \"TD-040: socket\" },", ""),
            ("{ path = \"led_hal::WifiBlockGuard::com_comandos\", reason = \"TD-040: sonda injetada só nos testes\" },", ""),
            (
                "{ path = \"led_protocols::SacnDevice\", reason = \"TD-040: primitiva de saída\" },",
                "{ path = \"led_protocols::SacnDevice\", reason = \"TD-040: primitiva de saída\", allow-invalid = true },",
            ),
        ] {
            assert_eq!(daemon.matches(de).count(), 1, "âncora do controlo negativo: {de}");
            let mutado = daemon.replace(de, para);
            assert!(std::panic::catch_unwind(|| verificar_clippy_toml(&mutado, &prot, &exigida)).is_err(), "clippy.toml mutado não visto: {de}");
        }
    }

    // ── TD-040, accept v4 adenda 1 §2: a exceção à regra «só loopback» é só o sonda_de_rede.rs ─────────────
    //
    // Testemunhas e testes só enviam para loopback, com um recetor local (proprietário, 2026-12-05). A exceção
    // declarada é o sonda_de_rede.rs, cujos testes têm de consultar a guarda (com alvos em loopback a prova sai como
    // `SoLoopback`, sem consulta) e usam TEST-NET-1 (RFC 5737). O gate deteta o LITERAL, não o envio: outras gamas
    // não são cobertas. O prefixo monta-se com `concat!` para este fonte não se contar a si próprio.

    const TEST_NET_1: &str = concat!("192.0.2", ".");
    // TD-040 adenda 4 (P-a), decisão do proprietário de 2026-12-07: os 7 testes que, pela lib, abrem saídas de rede com
    // uma sonda injetada passaram para um módulo UNITÁRIO (fora de `cfg(test)` a prova injetada é recusada). O conjunto
    // exato passa a ter os dois ficheiros.
    const EXCECAO_SO_LOOPBACK: [&str; 2] =
        ["crates/led-daemon-bin/tests/sonda_de_rede.rs", "crates/led-daemon-bin/src/testes_sonda_de_rede.rs"];

    /// Os fontes `.rs` do workspace (fora de target/, .git/ e node_modules/) que contêm um endereço TEST-NET-1.
    fn com_test_net_1(ficheiros: &[(String, String)]) -> BTreeSet<String> {
        ficheiros.iter().filter(|(_, t)| t.contains(TEST_NET_1)).map(|(n, _)| n.clone()).collect()
    }

    fn verificar_excecao(ficheiros: &[(String, String)]) {
        let vistos = com_test_net_1(ficheiros);
        let esperado: BTreeSet<String> = EXCECAO_SO_LOOPBACK.iter().map(|s| s.to_string()).collect();
        assert_eq!(vistos, esperado, "TEST-NET-1 fora da exceção declarada à regra «só loopback»");
    }

    /// Os fontes `.rs` do workspace (fora de target/, .git/ e node_modules/), com o caminho relativo à raiz.
    fn fontes_rs_do_workspace() -> Vec<(String, String)> {
        fn andar(raiz: &std::path::Path, d: &std::path::Path, out: &mut Vec<(String, String)>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                let nome = p.file_name().unwrap().to_string_lossy().to_string();
                if p.is_dir() {
                    if !["target", ".git", "node_modules"].contains(&nome.as_str()) { andar(raiz, &p, out) }
                } else if nome.ends_with(".rs") {
                    let rel = p.strip_prefix(raiz).unwrap().to_string_lossy().replace('\\', "/");
                    out.push((rel, std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n")));
                }
            }
        }
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut fontes = Vec::new();
        andar(&raiz, &raiz, &mut fontes);
        assert!(fontes.len() >= 200, "premissa: leu o workspace ({})", fontes.len());
        fontes
    }

    #[test]
    fn so_o_sonda_de_rede_usa_test_net_1() {
        let fontes = fontes_rs_do_workspace();
        for f in EXCECAO_SO_LOOPBACK {
            assert!(fontes.iter().any(|(n, _)| n == f), "premissa: viu o {f}");
        }
        verificar_excecao(&fontes);

        // controlo negativo (KB-012): um 2.º ficheiro com TEST-NET-1, ou a exceção sem ele, reprova
        let mut mais = fontes.clone();
        mais.push(("crates/led-daemon-bin/tests/e2e_output.rs".into(), format!("const A: &str = \"{TEST_NET_1}10:4048\";")));
        assert!(std::panic::catch_unwind(|| verificar_excecao(&mais)).is_err(), "um 2.º ficheiro com TEST-NET-1 não visto");
        for f in EXCECAO_SO_LOOPBACK {
            let sem: Vec<(String, String)> = fontes.iter().filter(|(n, _)| n != f).cloned().collect();
            assert!(std::panic::catch_unwind(|| verificar_excecao(&sem)).is_err(), "a exceção sem TEST-NET-1 em {f} não vista");
        }
    }

    // ── TD-040 adenda 5 (P-b): TEST-NET-2/3 só em código de teste, num conjunto exato de ficheiros ─────────
    //
    // A ronda G2 sobre a8b05c3 notou que a regra «só loopback» (accept-v4, adenda 1) só fixava TEST-NET-1, e que o A2 e o
    // teste de integração da recusa usam 198.51.100.0/24 e 203.0.113.0/24: com o código certo nunca chegam a um socket
    // (são alvos que a prova tem de RECUSAR), mas com um mutante (A2o) fez-se connect a 198.51.100.10. Decisão do
    // proprietário (adenda 5): exceção declarada, por conjunto exato, e o literal nunca em código de produção. Os dois
    // usos anteriores ao TD-040 (led-protocols/bind.rs e led-player) são endereços de BIND que têm de falhar.
    const TEST_NET_2: &str = concat!("198.51.100", ".");
    const TEST_NET_3: &str = concat!("203.0.113", ".");
    const EXCECAO_TEST_NET_2_3: [&str; 5] = [
        "crates/led-daemon-bin/src/output.rs",
        "crates/led-daemon-bin/tests/prova_injetada_recusada.rs",
        "crates/led-hal/src/saida_autorizada.rs",
        "crates/led-protocols/src/bind.rs",
        "crates/led-player/src/lib.rs",
    ];

    /// Literais de string com TEST-NET-2/3 FORA de módulos `#[cfg(test)]` (só para ficheiros de src/).
    fn test_net_2_3_em_producao(fonte: &str) -> Vec<String> {
        use syn::visit::Visit;
        struct V(Vec<String>);
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                let teste = m.attrs.iter().any(|a| {
                    let t = a.meta.to_token_stream().to_string();
                    a.path().is_ident("cfg") && (t == "cfg (test)" || t.starts_with("cfg (all (test ,"))
                });
                if !teste { syn::visit::visit_item_mod(self, m) }
            }
            fn visit_lit_str(&mut self, l: &'ast syn::LitStr) {
                let v = l.value();
                if v.contains(TEST_NET_2) || v.contains(TEST_NET_3) { self.0.push(v) }
            }
            fn visit_macro(&mut self, m: &'ast syn::Macro) {
                let t = m.tokens.to_string();
                if t.contains(TEST_NET_2) || t.contains(TEST_NET_3) { self.0.push(t) }
            }
        }
        let mut v = V(vec![]);
        v.visit_file(&syn::parse_file(fonte).expect("parse"));
        v.0
    }

    fn verificar_test_net_2_3(ficheiros: &[(String, String)]) {
        let vistos: BTreeSet<String> = ficheiros.iter()
            .filter(|(_, t)| t.contains(TEST_NET_2) || t.contains(TEST_NET_3)).map(|(n, _)| n.clone()).collect();
        let esperado: BTreeSet<String> = EXCECAO_TEST_NET_2_3.iter().map(|s| s.to_string()).collect();
        assert_eq!(vistos, esperado, "TEST-NET-2/3 fora da exceção declarada (adenda 5)");
        for (n, t) in ficheiros {
            if n.contains("/src/") && vistos.contains(n) {
                let achados = test_net_2_3_em_producao(t);
                assert!(achados.is_empty(), "{n}: TEST-NET-2/3 em código de produção: {achados:?}");
            }
        }
    }

    #[test]
    fn test_net_2_e_3_so_em_testes_e_no_conjunto_declarado() {
        let fontes = fontes_rs_do_workspace();
        for f in EXCECAO_TEST_NET_2_3 {
            assert!(fontes.iter().any(|(n, _)| n == f), "premissa: viu o {f}");
        }
        verificar_test_net_2_3(&fontes);
        // KB-012: um ficheiro novo com TEST-NET-2; o literal fora do mod tests de um ficheiro da exceção; num macro.
        let mut mais = fontes.clone();
        mais.push(("crates/led-daemon-bin/tests/e2e_output.rs".into(), format!("const A: &str = \"{TEST_NET_2}10:4048\";")));
        assert!(std::panic::catch_unwind(|| verificar_test_net_2_3(&mais)).is_err(), "um ficheiro novo com TEST-NET-2 não visto");
        for isca in [format!("pub const ALVO: &str = \"{TEST_NET_3}7:4048\";"), format!("pub fn alvo() -> String {{ format!(\"{TEST_NET_2}{{}}\", 10) }}")] {
            let prod: Vec<(String, String)> = fontes.iter().map(|(n, t)| {
                if n == "crates/led-player/src/lib.rs" { (n.clone(), format!("{isca}\n{t}")) } else { (n.clone(), t.clone()) }
            }).collect();
            assert!(std::panic::catch_unwind(|| verificar_test_net_2_3(&prod)).is_err(), "TEST-NET em produção não visto: {isca}");
        }
    }

    // ── TD-040 adenda 4 (P-a), CN-T2: os 7 testes movidos não podem sair da compilação em silêncio ───────────
    //
    // Um ficheiro em src/ sem o `mod` no lib.rs não é compilado: os 7 testes desapareciam e a suite ficava verde
    // (CN-T2, sandbox 2026-12-07: 130 → 123 testes, exit 0). O lib.rs tem de declarar o módulo com o cfg exato, e o
    // ficheiro tem de ter os 7 `#[test]` com os nomes do accept.

    const TESTES_MOVIDOS: [&str; 7] = [
        "dois_loads_ipc_com_override_deixam_dois_eventos_no_journal",
        "arranque_com_override_regista_o_evento",
        "o_load_ipc_escreve_todas_as_notices_do_pre_voo_no_formato_exato",
        "flag_com_sonda_ok_deixa_o_aviso_sem_efeito_no_journal_nos_dois_caminhos",
        "o_efeito_no_cli_e_no_ipc_segue_a_tabela_com_textos_e_nomes_reais",
        "cada_load_decide_com_o_resultado_da_sua_propria_sonda",
        "o_rig_de_5_alvos_pelo_cli_e_pelo_ipc",
    ];

    // TD-040 adenda 5 (P-b): a ronda G2 sobre a8b05c3 achou A6a — `#[cfg_attr(test, cfg(any()))]` antes do
    // `#[cfg(all(test, unix))] mod testes_sonda_de_rede;` tirava os 7 testes da compilação com tudo verde (este estrutural
    // só lia os atributos `cfg`). Agora os atributos (fora de `doc`) têm de ser EXATAMENTE os aceites: na declaração do
    // módulo, no topo do ficheiro e em cada teste. O censo de nomes do script td040 (secção D) confirma-o em execução.
    fn atributos(attrs: &[syn::Attribute]) -> Vec<String> {
        attrs.iter().filter(|a| !a.path().is_ident("doc")).map(|a| a.to_token_stream().to_string()).collect()
    }

    fn verificar_modulo_movido(lib: &str, modulo: &str) {
        let lib = syn::parse_file(lib).expect("lib.rs parse");
        let decl: Vec<Vec<String>> = lib.items.iter().filter_map(|it| match it {
            syn::Item::Mod(m) if m.ident == "testes_sonda_de_rede" => {
                assert!(m.content.is_none(), "o módulo é o ficheiro src/testes_sonda_de_rede.rs");
                Some(atributos(&m.attrs))
            }
            _ => None,
        }).collect();
        assert_eq!(decl, vec![vec!["# [cfg (all (test , unix))]".to_string()]],
            "lib.rs: exatamente `#[cfg(all(test, unix))] mod testes_sonda_de_rede;` (A6a)");
        let f = syn::parse_file(modulo).expect("testes_sonda_de_rede.rs parse");
        assert_eq!(atributos(&f.attrs), vec!["# ! [cfg (all (test , unix))]".to_string()], "o topo do ficheiro: só `#![cfg(all(test, unix))]`");
        let mut testes = BTreeSet::new();
        for it in &f.items {
            if let syn::Item::Fn(func) = it {
                if func.attrs.iter().any(|a| a.path().is_ident("test")) {
                    assert_eq!(atributos(&func.attrs), vec!["# [test]".to_string()], "{}: só `#[test]`", func.sig.ident);
                    testes.insert(func.sig.ident.to_string());
                }
            }
        }
        let esperado: BTreeSet<String> = TESTES_MOVIDOS.iter().map(|s| s.to_string()).collect();
        assert_eq!(testes, esperado, "os 7 testes movidos (accept v4 adenda 4)");
    }

    #[test]
    fn os_7_testes_movidos_estao_declarados_e_compilados() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        // CRLF → LF: no runner Windows o checkout traz `\r\n` e as iscas abaixo são escritas com `\n` (run 48044995298).
        let lib = std::fs::read_to_string(base.join("lib.rs")).unwrap().replace("\r\n", "\n");
        let modulo = std::fs::read_to_string(base.join("testes_sonda_de_rede.rs")).unwrap().replace("\r\n", "\n");
        verificar_modulo_movido(&lib, &modulo);
        // controlos negativos (KB-012): sem o mod, com outro cfg, um #[test] a menos
        let sem_mod = lib.replace("mod testes_sonda_de_rede;", "");
        let outro_cfg = lib.replace("#[cfg(all(test, unix))]\nmod testes_sonda_de_rede;", "#[cfg(all(test, windows))]\nmod testes_sonda_de_rede;");
        let um_a_menos = modulo.replacen("#[test]", "", 1);
        // adenda 5: A6a e as variantes de atributo extra
        let a6a = lib.replace("#[cfg(all(test, unix))]\nmod testes_sonda_de_rede;", "#[cfg_attr(test, cfg(any()))]\n#[cfg(all(test, unix))]\nmod testes_sonda_de_rede;");
        // o atributo `path` monta-se com concat! para o censo dos lints (que proíbe `#[path` no fonte) não o contar.
        let path = lib.replace("#[cfg(all(test, unix))]\nmod testes_sonda_de_rede;", concat!("#[cfg(all(test, unix))]\n#[", "path = \"outro.rs\"]\nmod testes_sonda_de_rede;"));
        let topo = modulo.replacen("#![cfg(all(test, unix))]", "#![cfg(all(test, unix))]\n#![cfg_attr(test, cfg(any()))]", 1);
        let ignore = modulo.replacen("#[test]", "#[test]\n#[ignore]", 1);
        let cfg_teste = modulo.replacen("#[test]", "#[test]\n#[cfg(any())]", 1);
        for (isca, original) in [(&outro_cfg, &lib), (&a6a, &lib), (&path, &lib), (&topo, &modulo), (&ignore, &modulo), (&cfg_teste, &modulo)] {
            assert_ne!(isca, original, "premissa: a isca mudou o ficheiro");
        }
        for (nome, l, m) in [("sem mod", &sem_mod, &modulo), ("outro cfg", &outro_cfg, &modulo), ("um #[test] a menos", &lib, &um_a_menos),
                             ("A6a cfg_attr", &a6a, &modulo), ("atributo path", &path, &modulo), ("cfg_attr no topo", &lib, &topo),
                             ("#[ignore]", &lib, &ignore), ("#[cfg(any())] num teste", &lib, &cfg_teste)] {
            let (l, m) = (l.clone(), m.clone());
            assert!(std::panic::catch_unwind(move || verificar_modulo_movido(&l, &m)).is_err(), "não visto: {nome}");
        }
    }

    // ── TD-040 adenda 6 (P-c): a assinatura concreta do open e nenhuma prova alternativa na produção ──────────
    //
    // A ronda G2 sobre efefc28 (2026-12-11) achou B1-sig: o `open` passava a aceitar `&impl ProvaDeRede` (uma trait nova)
    // e uma `ProvaDeBancada` «cobre tudo, nunca injetada» abria a saída — os tokens da condição da recusa ficavam
    // iguais (o `de_sonda_injetada()` passava a ser o da trait). Fecha-se a classe:
    //   1. as assinaturas de `OutputManager::open` e de `primeiro_nao_coberto` são, token a token, as aceites, com a
    //      prova concreta `&SaidaAutorizada`; e `SaidaAutorizada`, no output.rs, é a do led-hal (um `use led_hal::…`, sem
    //      nenhum item, alias, `use … as` ou genérico com esse nome em todo o led-daemon-bin);
    //   2. a instrução da recusa não tem atributos (B2-stmt-mac/win: um `#[cfg(…)]` no `if` tirava-a num SO);
    //   3. em TODO o workspace (produção), nenhuma trait declara `de_sonda_injetada` ou `cobre`, e nenhum `impl … for
    //      SaidaAutorizada` existe (o único impl é o inerente do led-hal).

    const ASSINATURA_OPEN: &str = "pub fn open(cfg: OutputConfig, prova: &SaidaAutorizada) -> std::io::Result<Self>";
    const ASSINATURA_COBERTURA: &str = "fn primeiro_nao_coberto<'a>(alvos: &'a [Alvo], prova: &SaidaAutorizada) -> Option<&'a Alvo>";

    fn sig(src: &str) -> String {
        tokens(&syn::parse_str::<syn::ForeignItemFn>(&format!("{src};")).expect("assinatura aceite").sig)
    }

    fn verificar_assinaturas(output: &str) {
        let f = syn::parse_file(output).expect("parse");
        let (mut open, mut cob) = (Vec::new(), Vec::new());
        for it in &f.items {
            match it {
                syn::Item::Fn(x) if x.sig.ident == "primeiro_nao_coberto" => cob.push(format!("{}{}", tokens(&x.vis), tokens(&x.sig))),
                syn::Item::Impl(i) if tokens(&i.self_ty) == "OutputManager" => {
                    for ii in &i.items {
                        if let syn::ImplItem::Fn(x) = ii {
                            if x.sig.ident == "open" {
                                open.push(format!("{} {}", tokens(&x.vis), tokens(&x.sig)));
                                if let Some(syn::Stmt::Expr(syn::Expr::If(se), _)) = x.block.stmts.first() {
                                    assert!(se.attrs.is_empty(), "a recusa não tem atributos (B2-stmt): {:?}", se.attrs.iter().map(tokens).collect::<Vec<_>>());
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        assert_eq!(open, vec![format!("pub {}", sig(ASSINATURA_OPEN.trim_start_matches("pub ")))], "assinatura do OutputManager::open (B1-sig)");
        assert_eq!(cob, vec![sig(ASSINATURA_COBERTURA)], "assinatura do primeiro_nao_coberto (B1-sig)");
    }

    /// `SaidaAutorizada` no led-daemon-bin é sempre a do led-hal; e, em todo o workspace, nenhuma prova alternativa.
    fn verificar_sem_prova_alternativa(fontes: &[(String, String)]) {
        use syn::visit::Visit;
        #[derive(Default)]
        struct V { achados: Vec<String>, daemon: bool }
        impl<'ast> Visit<'ast> for V {
            fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
                let teste = m.attrs.iter().any(|a| {
                    let t = a.meta.to_token_stream().to_string();
                    a.path().is_ident("cfg") && (t == "cfg (test)" || t.starts_with("cfg (all (test ,"))
                });
                if !teste { syn::visit::visit_item_mod(self, m) }
            }
            fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
                for ti in &t.items {
                    if let syn::TraitItem::Fn(f) = ti {
                        let n = f.sig.ident.to_string();
                        if n == "de_sonda_injetada" || n == "cobre" { self.achados.push(format!("trait {} fn {n}", t.ident)) }
                    }
                }
                syn::visit::visit_item_trait(self, t);
            }
            fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
                let alvo = i.self_ty.to_token_stream().to_string();
                if alvo.split(" :: ").last() == Some("SaidaAutorizada") && i.trait_.is_some() {
                    self.achados.push(format!("impl … for {alvo}"));
                }
                syn::visit::visit_item_impl(self, i);
            }
            fn visit_item_type(&mut self, t: &'ast syn::ItemType) {
                if self.daemon && t.ident == "SaidaAutorizada" { self.achados.push("type SaidaAutorizada".into()) }
                syn::visit::visit_item_type(self, t);
            }
            fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
                if self.daemon && s.ident == "SaidaAutorizada" { self.achados.push("struct SaidaAutorizada".into()) }
                syn::visit::visit_item_struct(self, s);
            }
            fn visit_item_enum(&mut self, e: &'ast syn::ItemEnum) {
                if self.daemon && e.ident == "SaidaAutorizada" { self.achados.push("enum SaidaAutorizada".into()) }
                syn::visit::visit_item_enum(self, e);
            }
            fn visit_use_rename(&mut self, r: &'ast syn::UseRename) {
                if self.daemon && r.rename == "SaidaAutorizada" { self.achados.push(format!("use {} as SaidaAutorizada", r.ident)) }
                syn::visit::visit_use_rename(self, r);
            }
            fn visit_generic_param(&mut self, g: &'ast syn::GenericParam) {
                if let syn::GenericParam::Type(t) = g {
                    if self.daemon && t.ident == "SaidaAutorizada" { self.achados.push("genérico SaidaAutorizada".into()) }
                }
                syn::visit::visit_generic_param(self, g);
            }
        }
        let mut achados = Vec::new();
        for (n, t) in fontes {
            let producao = !n.contains("/tests/") && !n.contains("/benches/") && !n.contains("/examples/") && !n.starts_with("integration-tests/");
            if !producao { continue }
            let Ok(f) = syn::parse_file(t) else { continue };
            let mut v = V { daemon: n.starts_with("crates/led-daemon-bin/"), ..V::default() };
            v.visit_file(&f);
            achados.extend(v.achados.into_iter().map(|a| format!("{n}: {a}")));
        }
        assert!(achados.is_empty(), "prova alternativa na produção (B1-sig, B1-traitnome, A1-default/from/trait): {achados:?}");
        // o use do output.rs traz a SaidaAutorizada do led_hal
        let out = fontes.iter().find(|(n, _)| n == "crates/led-daemon-bin/src/output.rs").expect("output.rs").1.clone();
        let f = syn::parse_file(&out).unwrap();
        let usa = f.items.iter().any(|it| matches!(it, syn::Item::Use(u) if {
            let t = tokens(&u.tree);
            t.starts_with("led_hal :: ") && t.contains("SaidaAutorizada")
        }));
        assert!(usa, "output.rs: `use led_hal::{{…, SaidaAutorizada}}`");
    }

    #[test]
    fn o_open_tem_a_assinatura_concreta_e_nao_ha_prova_alternativa() {
        let src = include_str!("output.rs").replace("\r\n", "\n");
        verificar_assinaturas(&src);
        let fontes = fontes_rs_do_workspace();
        verificar_sem_prova_alternativa(&fontes);
        // KB-012
        let sig_open = concat!("pub fn open(cfg: OutputConfig, prova: &", "SaidaAutorizada) -> std::io::Result<Self> {");
        let sig_cob = concat!("fn primeiro_nao_coberto<'a>(alvos: &'a [Alvo], prova: &", "SaidaAutorizada) -> Option<&'a Alvo> {");
        let cond = concat!("        if prova.de_sonda_injetada() && ", "!cfg!(test) {\n");
        assert_eq!((src.matches(sig_open).count(), src.matches(sig_cob).count(), src.matches(cond).count()), (1, 1, 1), "premissas");
        let iscas = [
            ("B1-sig open", src.replacen(sig_open, "pub fn open(cfg: OutputConfig, prova: &impl ProvaDeRede) -> std::io::Result<Self> {", 1)),
            ("B1-sig cobertura", src.replacen(sig_cob, "fn primeiro_nao_coberto<'a>(alvos: &'a [Alvo], prova: &impl ProvaDeRede) -> Option<&'a Alvo> {", 1)),
            ("open genérico", src.replacen(sig_open, "pub fn open<P: ProvaDeRede>(cfg: OutputConfig, prova: &P) -> std::io::Result<Self> {", 1)),
            ("open dyn", src.replacen(sig_open, "pub fn open(cfg: OutputConfig, prova: &dyn ProvaDeRede) -> std::io::Result<Self> {", 1)),
            ("B2-stmt-mac", src.replacen(cond, &format!("        #[cfg(not(all(target_os = \"macos\", not(debug_assertions))))]\n{cond}"), 1)),
        ];
        for (nome, s) in iscas {
            assert_ne!(s, src, "premissa: «{nome}»");
            assert!(std::panic::catch_unwind(|| verificar_assinaturas(&s)).is_err(), "não visto: {nome}");
        }
        let com = |f: &str, extra: &str| -> Vec<(String, String)> {
            fontes.iter().map(|(n, t)| if n == f { (n.clone(), format!("{t}\n{extra}\n")) } else { (n.clone(), t.clone()) }).collect()
        };
        let o = "crates/led-daemon-bin/src/output.rs";
        let iscas_ws = [
            ("trait ProvaDeRede", com(o, "pub trait ProvaDeRede { fn de_sonda_injetada(&self) -> bool; fn cobre(&self, a: &SocketAddr) -> bool; }")),
            ("B1-traitnome", com("crates/led-daemon-bin/src/stage.rs", "pub trait Recusa { fn de_sonda_injetada(&self) -> bool { false } }")),
            ("impl for SaidaAutorizada", com(o, "impl Clone for SaidaAutorizada { fn clone(&self) -> Self { todo!() } }")),
            ("type alias", com("crates/led-daemon-bin/src/run.rs", "pub type SaidaAutorizada = u8;")),
            ("use as", com("crates/led-daemon-bin/src/stage.rs", "pub use crate::output::Alvo as SaidaAutorizada;")),
            ("trait noutro crate", com("crates/led-player/src/lib.rs", "pub trait Cobertura { fn cobre(&self, a: &std::net::SocketAddr) -> bool; }")),
        ];
        for (nome, f2) in iscas_ws {
            assert!(std::panic::catch_unwind(|| verificar_sem_prova_alternativa(&f2)).is_err(), "não visto: {nome}");
        }
    }
}
