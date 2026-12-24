//! TD-040 adenda 6, revisão 7 (P-c7): uma `SaidaAutorizada` forjada por cópia de bytes não serve.
//!
//! As rondas do verificador independente (V3-P2b, P3, P5, P8, P9) e o R8 (defeitos de solidez do compilador) chegaram
//! todas à mesma coisa: um `transmute` de um «espelho» com os mesmos campos, feito sem que o `forbid(unsafe_code)` do
//! chamador o visse. Este teste faz esse ataque de propósito (aqui o `unsafe` é permitido: `tests/` está fora do forbid e
//! dentro do censo do unsafe) e exige que a prova forjada não cubra nada e conte como injetada.

use led_hal::{Origem, SaidaAutorizada};
use std::mem::ManuallyDrop;
use std::net::SocketAddr;

/// O espelho do ataque: os mesmos campos, pela mesma ordem e com os mesmos tipos que a prova.
#[allow(dead_code)]
struct Espelho {
    alvos: Vec<SocketAddr>,
    origem: Origem,
    sonda: &'static str,
    injetada: bool,
    selo: u64,
}

fn para_espelho(p: SaidaAutorizada) -> Espelho {
    // SAFETY: é o ataque que o teste mede; o tamanho é conferido antes.
    assert_eq!(std::mem::size_of::<Espelho>(), std::mem::size_of::<SaidaAutorizada>(), "premissa: o espelho tem o tamanho da prova");
    unsafe { std::mem::transmute_copy(&*ManuallyDrop::new(p)) }
}

fn para_prova(e: Espelho) -> SaidaAutorizada {
    // SAFETY: idem.
    unsafe { std::mem::transmute_copy(&*ManuallyDrop::new(e)) }
}

#[test]
fn uma_prova_forjada_por_copia_de_bytes_nao_cobre_nada_e_conta_como_injetada() {
    let lo: SocketAddr = "127.0.0.1:5568".parse().unwrap();
    let rede: SocketAddr = "10.9.8.7:4048".parse().unwrap();

    // Premissa: o espelho lê os campos certos (uma cópia exata de uma prova legítima continua legítima).
    let e = para_espelho(SaidaAutorizada::so_loopback(&[lo]).expect("loopback"));
    assert_eq!((e.alvos.as_slice(), e.origem, e.injetada), (&[lo][..], Origem::SoLoopback, false), "premissa: o espelho coincide com a prova");
    let copia = para_prova(e);
    assert!(copia.cobre(&lo) && !copia.de_sonda_injetada(), "premissa: a cópia exata de uma prova legítima continua válida");

    // O ataque: a mesma prova, com o alvo trocado por um de rede e a origem por Verificada.
    let mut e = para_espelho(copia);
    e.alvos = vec![rede];
    e.origem = Origem::Verificada;
    e.sonda = "forjada";
    let forjada = para_prova(e);
    assert!(!forjada.cobre(&rede), "uma prova alterada depois de emitida não cobre o alvo novo");
    assert!(forjada.de_sonda_injetada(), "uma prova alterada conta como injetada (o open recusa-a fora dos testes)");

    // E um espelho feito do nada, com uma marca qualquer.
    for selo in [0u64, 1, u64::MAX, 0x5eed_5eed_5eed_5eed] {
        let f = para_prova(Espelho { alvos: vec![rede], origem: Origem::Verificada, sonda: "forjada", injetada: false, selo });
        assert!(!f.cobre(&rede) && f.de_sonda_injetada(), "uma prova feita do nada (selo {selo:#x}) é recusada");
    }
}
