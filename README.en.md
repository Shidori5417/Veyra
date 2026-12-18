# Veyra

[Türkçe](README.md) · Windows 10/11 x64 · Experimental

Veyra starts the Discord desktop client with a local HTTP CONNECT proxy for one session. The custom Rust interface includes a GPU-rendered glass button, light and dark themes and reduced motion.

![Veyra dark preview](docs/dark.png)

This screenshot shows the running offline preview with simulated time and latency.

## Getting started

1. Quit Discord completely, including its tray process. An existing instance may ignore new proxy settings.
2. Run Veyra.exe as a normal user. The standard Discord installation is required. PTB and Canary are unsupported.
3. Open settings and enable English. Leave the automatic profile selected and press **Connect**. Veyra validates an HTTPS response through its local proxy and launches Discord.
4. Minimize to the Windows tray. Click the icon to restore the window.
5. After disconnecting or changing profiles, fully quit Discord. To return to ordinary use, start it from its own shortcut.

Clicking Profile ends the session and cycles through automatic, direct and split modes. Automatic tries ordinary forwarding first and can split the first TLS record into two records. Auto-connect runs when Veyra starts. Starting at Windows sign-in is a separate installer option.

Enter or Space toggles the connection. Comma opens settings and Escape closes them. Use `veyra.exe --preview` for an offline demo.

## Scope and limitations

- Connected means the web check succeeded and the client launch request was accepted. It does not confirm login, message delivery or voice. Latency measures the entire HTTPS check.
- Only allowlisted Discord domains on TCP 443 over IPv4 are supported. Veyra uses system DNS. UDP voice, external links and DNS or IP restrictions may still prevent normal use.
- Checks run every minute with up to three retries after connection loss. Quitting Veyra stops the proxy. System proxy settings, DNS and trust stores remain unchanged.
- The proxy binds a random port on 127.0.0.1. Other local processes can use it for allowed destinations. It does not decrypt client traffic. Preferences stay in `%LOCALAPPDATA%\Veyra\settings.json`.
- Windows runtime behavior, Turkish ISP connectivity and physical refresh rates remain unverified. Binaries are unsigned.

## Build

Install stable Rust, Windows SDK and Visual Studio C++ tools. Inno Setup 6 is optional for packaging.

```powershell
cargo test --locked
cargo run --locked -- --preview
cargo build --release --locked
iscc installer/Veyra.iss
```

Rust implements widgets and input handling. The renderer combines winit, wgpu, WGSL, tiny-skia and fontdue. FIFO presentation and elapsed-time animation avoid a fixed 60 FPS cap. Actual presentation depends on the driver and Windows compositor.
