//! TD-040 adenda 6, revisão 8 (P-c8): a chave do selo não se recupera pelos `RandomState` seguintes do mesmo thread.
//!
//! Binário de teste próprio (um processo só para ele), para que a 1.ª prova do processo seja a deste teste: assim o
//! ataque é determinístico (a chave nasce, se nascer no thread do chamador, exatamente antes do `RandomState` lido).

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

fn para_prova(e: Espelho) -> SaidaAutorizada {
    assert_eq!(std::mem::size_of::<Espelho>(), std::mem::size_of::<SaidaAutorizada>(), "premissa: o espelho tem o tamanho da prova");
    // SAFETY: é o ataque que o teste mede.
    unsafe { std::mem::transmute_copy(&*ManuallyDrop::new(e)) }
}

/// V3-P10 (verificador, rev7): `RandomState::new()` no mesmo thread devolve o mesmo `k1` e `k0 + 1` a cada chamada. Se a
/// chave do selo nascer de um `RandomState::new()` no thread do chamador, quem a seguir pede outro e lê as chaves (com
/// `unsafe`) recupera a chave do selo por subtração e calcula a marca certa para uma prova forjada. Este teste faz esse
/// ataque de propósito e exige que nenhuma das marcas assim calculadas sirva (P-c8: a chave nasce num thread próprio).
#[test]
fn a_chave_do_selo_nao_se_recupera_pelos_randomstate_seguintes_do_mesmo_thread() {
    use std::collections::hash_map::RandomState;
    use std::hash::BuildHasher;
    let lo: SocketAddr = "127.0.0.1:5569".parse().unwrap();
    let rede: SocketAddr = "10.9.8.6:4048".parse().unwrap();
    // A 1.ª prova deste thread cria a chave (se ainda não existir neste processo).
    let _ = SaidaAutorizada::so_loopback(&[lo]).expect("loopback");
    // O ataque: as chaves do RandomState seguinte deste thread.
    assert_eq!(std::mem::size_of::<RandomState>(), 16, "premissa: RandomState = (k0, k1)");
    // SAFETY: é o ataque que o teste mede.
    let (k0, k1): (u64, u64) = unsafe { std::mem::transmute(RandomState::new()) };
    let alvos = [rede];
    let mut recusadas = 0;
    for n in 0..4096u64 {
        for k0c in [k0.wrapping_sub(n), k0.wrapping_add(n)] {
            // SAFETY: idem.
            let rs: RandomState = unsafe { std::mem::transmute((k0c, k1)) };
            let selo = rs.hash_one((&alvos[..], 1u8, "forjada", false));
            let f = para_prova(Espelho { alvos: vec![rede], origem: Origem::Verificada, sonda: "forjada", injetada: false, selo });
            assert!(!f.cobre(&rede) && f.de_sonda_injetada(), "V3-P10: a chave do selo recuperou-se com k0 ∓ {n}");
            recusadas += 1;
        }
    }
    assert_eq!(recusadas, 8192, "premissa: todas as tentativas correram");
}
