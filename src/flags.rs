//! Chaves de ambiente que o app consulta durante a execução.
//!
//! `std::env::var_os` percorre e tranca o ambiente do processo a cada chamada;
//! aqui cada chave é lida uma única vez e o resto é um `bool` em cache.

use std::sync::OnceLock;

macro_rules! flags {
    ($($(#[$meta:meta])* $name:ident => $var:literal),* $(,)?) => {
        $(
            $(#[$meta])*
            pub fn $name() -> bool {
                static FLAG: OnceLock<bool> = OnceLock::new();
                *FLAG.get_or_init(|| std::env::var_os($var).is_some())
            }
        )*
    };
}

flags! {
    /// Diagnóstico geral: abre o cofre, as mensagens de estado das sessões.
    debug => "AVELOG_DEBUG",
    /// Diagnóstico do SSH: mensagens de pty, shell e canais.
    debug_ssh => "AVELOG_DEBUG_SSH",
    /// Medição de memória (`src/mem.rs`): imprime o consumo a cada 2 s.
    mem => "AVELOG_MEM",
    /// Banco de testes da interface: percorre modais, toasts e seletores.
    test_ui => "AVELOG_TEST_UI",
}
