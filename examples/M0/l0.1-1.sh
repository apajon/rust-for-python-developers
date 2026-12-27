# Installation initiale avec accès réseau
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup default stable
rustup show
rustc -vV
cargo --version
rustup component list --installed
