# Secret Messages for Sunbird

A plugin build for [Sunbird](https://github.com/sunbird-tools/sunbird), Which lets you send secret messages with a password which look normal to others, but anyone with this plugin and the password to your message can see the REAL secret message.

## Install

1. Download `secret-messages.wasm` from the latest GitHub release.
2. In Sunbird, open **Settings -> Sunbird -> Plugins** and install the file.
3. Enable **Secret Messages** if it isn't already on.
4. Press the lock button in the message box to send one, or choose **Secret Message** in a message's menu to open one.

## How to use
- To send a secret message, you can click the <img src="./lock.svg" width="16" height="16" /> icon in the right side of your message box, which opens a [Dialog box](https://github.com/user-attachments/assets/936f7b36-15eb-4f87-a405-2a3dd7583d74) where you can write your secret message and send it.
- To view a secret message, right-click on the message and click [the button that says "Secret Message"](https://github.com/user-attachments/assets/e66e9edc-3a58-4118-af8d-17862a4acb87) and enter the password to reveal the secret message in the [Dialog box](https://github.com/user-attachments/assets/fc31b8f6-02d9-4d3d-a0df-e66ead4837f4).

## Build from source

You need Rust through `rustup` (the checked-in toolchain file installs the pinned nightly, `rust-src`, and the `wasm32-unknown-unknown` target), [Binaryen](https://github.com/WebAssembly/binaryen/releases) `wasm-opt` on `PATH` or set `WASM_OPT`, and a checkout of [Sunbird](https://github.com/sunbird-tools/sunbird) for its `plugin-pack` tool. From the folder that holds both clones:

```
git clone https://github.com/sunbird-tools/sunbird.git sunbird

$env:WASM_OPT = "C:\path\to\binaryen\bin\wasm-opt.exe"
Push-Location sunbird
try {
   cargo run --release -p plugin-pack -- ..\Secret-Messages\secret-messages --out ..\Secret-Messages\dist
} finally {
   Pop-Location
}
```

That writes `dist/secret-messages.wasm`.

To run the host-side tests, step out of the clone so the plugin's WebAssembly Cargo config stays out of the way, and use your machine's native host triple:

```
cargo +nightly-2026-11-20 test --manifest-path Secret-Messages/Cargo.toml --target x86_64-pc-windows-msvc -p secret-messages --lib
```

The model carries 12 tests: SHA-256, HMAC-SHA256, PBKDF2, and ChaCha20 against known vectors, plus blob and stegano round-trips and the cover-embedding edge cases.

## Screenshots

<p><strong>Sending a secret message</strong></p>

<p>
<img width="1055" height="767" src="https://github.com/user-attachments/assets/936f7b36-15eb-4f87-a405-2a3dd7583d74" />
</p>

<p>&nbsp;</p>

<p><strong>"Secret Message" context menu button added to a message when you right-click it (to reveal the secret message)</strong></p>

<p>
<img width="499" height="192" src="https://github.com/user-attachments/assets/e66e9edc-3a58-4118-af8d-17862a4acb87" />
</p>

<p>&nbsp;</p>

<p><strong>Unlocking a Secret Message</strong></p>

<p>
<img width="1078" height="352" src="https://github.com/user-attachments/assets/fc31b8f6-02d9-4d3d-a0df-e66ead4837f4" />
</p>

<p>&nbsp;</p>

<p><strong>The Secret Message displayed after entering the correct Password</strong></p>

<p>
<img width="342" height="155" src="https://github.com/user-attachments/assets/a5592209-9ac0-4236-b651-8119f8ef3d14" />
</p>

## Scope

This is not affiliated with Discord. Using custom clients do have a chance to get your account terminated. Use this at your own risk (I am not responsible for any action taken against your account from discord due to the use of this plugin.)
