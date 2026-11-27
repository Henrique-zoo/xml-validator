//! Ponto de entrada reservado para o servidor LSP do SDP.
//!
//! A futura implementação traduzirá as mensagens do protocolo para `sdp-ide`.
//! Enquanto isso, o executável informa a indisponibilidade em stderr, preservando
//! stdout para o transporte do protocolo.

use std::process::ExitCode;

/// Informa que o servidor ainda não está implementado.
fn main() -> ExitCode {
    eprintln!("O servidor sdp-lsp ainda não está implementado. Use sdp-cli para validar arquivos.");
    ExitCode::from(2)
}
