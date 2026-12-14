//! Zet derleyicisinin on ucu (parser, AST, analizler, kod uretici).
//!
//! Bu kutuphane hedefi agir bagimliliklar (tokio, axum, sqlx, ...) olmadan
//! derlenebilir: `cargo build --lib --no-default-features`. Zet Playground
//! bunu wasm32-unknown-unknown icin derleyip tarayicida kullanir.
//! `zet-compiler` ikilisi kendi modul agacini kullanmaya devam eder.

pub mod analysis;
pub mod ast;
pub mod codegen;
pub mod parser;

/// Derleyici surumu (`zet-compiler --version` ile ayni).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
