//! Validador offline dos XMLs do SDP, com modelos tipados e diagnósticos localizados.
//!
//! O chamador conserva o texto XML e o [`interner::Interner`] usado no parsing.
//! [`validation::Validador`] reutiliza o catálogo incorporado entre documentos;
//! cada [`xml::reader::ParsedAtracacoes`] possui seus próprios mapas de origem.
//! Esta é a biblioteca `sdp-core`; em Rust, seu nome é `sdp_core`.
//! A biblioteca não faz I/O nem altera os documentos. `sdp-cli` lê arquivos em lote;
//! `sdp-ide` reservará a análise e o estado de documentos para editores.

#![warn(missing_docs, rustdoc::broken_intra_doc_links)]

/// Apresentação textual compartilhada entre erros de leitura e validação.
pub mod diagnostic;
/// Interner para reutilizar identificares para strings iguais.
pub mod interner;
/// Espaço reservado para parsers de outros formatos de entrada.
pub mod parsers;
/// Catálogos locais incorporados ao executável.
pub mod reference_data;
/// Texto-fonte, intervalos de bytes e localização para diagnósticos.
pub mod source;
/// Regras semânticas e árvore de diagnósticos do SDP.
pub mod validation;
/// Modelos XML, reader e espaço reservado para escrita.
pub mod xml;

#[cfg(all(test, feature = "local-tests"))]
extern crate self as sdp_core;

/// Apoio dos testes privados, habilitado somente quando os arquivos locais existem.
#[cfg(all(test, feature = "local-tests"))]
mod test_support {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/common/mod.rs"
    ));
}
