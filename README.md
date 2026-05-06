# VoidVault

条目级可否认加密保险箱。在交出一切之后，仍然保留只有思想能触及的秘密。

## 构建

```bash
cd desktop
pnpm install
pnpm tauri build


---

## `LICENSE`


---

## 一、核心库 `core/`

### `core/Cargo.toml`

```toml
[package]
name = "voidvault-core"
version = "1.0.0"
edition = "2021"

[dependencies]
aes-gcm = "0.10"
hkdf = "0.12"
sha2 = "0.10"
argon2 = "0.5"
rand = "0.8"
rand_chacha = "0.3"
zeroize = { version = "1.6", features = ["zeroize_derive"] }
shrouded = "0.2"
subtle = "2.5"
serde = { version = "1.0", features = ["derive"] }
bincode = "1.3"
thiserror = "1.0"
anyhow = "1.0"
bytemuck = { version = "1.13", features = ["derive"] }
