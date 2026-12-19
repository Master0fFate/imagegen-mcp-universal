# imagegen-mcp-universal

A native [MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) server for viewing, generating and editing images. Any client that can launch a local **stdio** server can call the tools. No Python or Node.js runtime is needed.

Inspect an existing screenshot without configuring a backend. To make or edit pictures, run a model on your GPU, connect ComfyUI, or use an OpenAI-compatible image service. Full-size results stay on disk; your client gets file paths and compact JPEG previews.

[Releases](https://github.com/Master0fFate/imagegen-mcp-universal/releases) · [Client setup](#connect-a-client) · [Tools](#tools) · [Backends](#backends) · [Build](#build-from-source)

![Setup dashboard showing hardware, configured backends, compatible models and recent pictures](docs/overview.png)

## Quick start

1. Download the [release](https://github.com/Master0fFate/imagegen-mcp-universal/releases/latest) ZIP ending in `windows-x64`, `macos` (Apple Silicon and Intel), `linux-x64` or `linux-arm64`. Extract it to a permanent folder. On macOS and Linux, run `chmod +x imagegen-mcp-universal` there if needed.
2. [Connect your client](#connect-a-client) using the absolute path to `imagegen-mcp-universal` (`imagegen-mcp-universal.exe` on Windows), with **no arguments**. Restart the client and ask it to call `list_backends`. An empty list is fine for `view_image`.
3. For generation or editing, ask the client to call `open_setup`, or run `imagegen-mcp-universal setup` in a terminal. Add a [backend](#backends), then press **Test**. This creates a real image and may cost money on a hosted service.

Try: “Inspect the screenshot at `/work/site/home.png` and tell me which labels are hard to read.” Or: “Generate a wide photograph of a lighthouse at dusk and save it to `/work/site/public/hero.png`.”

## Connect a client

The server uses stdin and stdout for MCP, not HTTP. Running the binary with no arguments in a terminal waits for protocol messages. The browser setup URL is not an MCP endpoint.

### JSON clients

For clients with an `mcpServers` section, such as Cursor (`.cursor/mcp.json`), Claude Desktop or Gemini CLI, merge this entry into your configuration:

```json
{
  "mcpServers": {
    "imagegen": {
      "command": "/absolute/path/to/imagegen-mcp-universal",
      "args": []
    }
  }
}
```

On Windows, use a path such as `C:/Tools/imagegen-mcp-universal.exe`. For VS Code, use `.vscode/mcp.json` with `servers` instead of `mcpServers` and add `"type": "stdio"` alongside `command`.

### Codex

```sh
codex mcp add imagegen -- /absolute/path/to/imagegen-mcp-universal
```

Alternatively, in [`~/.codex/config.toml`](https://developers.openai.com/codex/mcp/):

```toml
[mcp_servers.imagegen]
command = "/absolute/path/to/imagegen-mcp-universal"
tool_timeout_sec = 600
```

### Claude Code

```sh
claude mcp add --transport stdio imagegen -- /absolute/path/to/imagegen-mcp-universal
```

For the optional bundled skills, install the plugin **instead** of adding the command:

```sh
claude plugin marketplace add Master0fFate/imagegen-mcp-universal
claude plugin install imagegen-mcp-universal@imagegen-mcp-universal
```

Run `/imagegen-mcp-universal:setup` to configure a backend. Clients that support binary MCP bundles can also import the release `.mcpb` directly.

## Tools

| Tool | Inputs and results |
|---|---|
| `view_image` | `path` to a local PNG, JPEG or WebP. Returns original dimensions, format and a JPEG preview up to 1536 px on the long edge. |
| `generate_image` | `prompt`, optional `width`, `height`, `count` (1–4), `backend` and `save_to`. Returns saved paths, timing, notes and previews up to 512 px. |
| `edit_image` | `images` (main image first), `prompt`, optional `mask` and generation options. Editing, references and masks depend on the backend. |
| `list_backends` | Configured backends, default, output directory and config path. |
| `open_setup` | Opens a local dashboard and returns its temporary URL. |

`view_image` decodes the file locally. Your client must pass MCP image results to a vision-capable model for visual interpretation. Text-only clients can still use the metadata and generated file paths. The server does not run a captioning model.

Use absolute paths accessible to the **server process**, especially in containers or remote workspaces. Relative paths resolve from its working directory, not necessarily your project. `save_to` accepts a folder ending in `/` or a filename. It makes an additional copy with the actual image extension and adds a suffix rather than overwriting a file.

## Backends

Choose a default in **Backends** or set `backend` on an individual request. Some backends accept `negative_prompt`, `seed`, `steps`, `guidance` or provider-specific fields in `params`.

![Configured local, ComfyUI and online backends with test and default controls](docs/backends.png)

### Local models

Open **Local models**, select a variant that fits your hardware and press **Install**. The server downloads [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) and model files with pinned checksums. To reuse files, point **Existing files** at your ComfyUI `models` directory first.

![Local model sizes and VRAM requirements](docs/models.png)

| Model | Downloads | Minimum VRAM | Editing |
|---|---|---|---|
| Qwen-Image 2.1 | int8 18 GB · Q4 10.7 GB · Q3 9.7 GB | 20 · 12 · 8 GB | Yes |
| Qwen-Image 2.1 Turbo | int8 18 GB | 20 GB | Yes |
| Z-Image Turbo | Q8 11.2 GB · Q4 6.7 GB | 12 · 6 GB | No |

Managed local inference is available on Windows x64, Linux x64 and Apple Silicon. Use ComfyUI or an image API on Linux arm64 and Intel Macs. Run `imagegen-mcp-universal hw` to see detected hardware and engine preferences. The first generation loads the model; allow several minutes in your client's tool timeout. The engine stops after 10 idle minutes by default.

### ComfyUI

Connect your running instance, load its model lists and select the Qwen-Image files, or import a workflow from **Workflow → Export (API)**. Use `{{prompt}}` for the positive prompt. Other placeholders: `{{negative_prompt}}`, `{{seed}}`, `{{width}}`, `{{height}}`, `{{steps}}`, `{{guidance}}`, `{{count}}`, `{{image}}`.

### Image APIs

Under **Online service**, enter the base URL (including `/v1` if required), model and key. The server appends `/images/generations` or `/images/edits`. Custom auth headers and request fields are under **Custom settings**. You can also configure a backend from a terminal:

```sh
imagegen-mcp-universal backend set studio openai https://example.com/v1 my-image-model
imagegen-mcp-universal key set studio
```

`key set` reads the key from stdin until EOF. Keep keys out of prompts and project configuration.

## Storage and privacy

- Run `imagegen-mcp-universal paths` to see the active data, output, model, engine and log locations. New installations use the OS application data directory and `Pictures/imagegen-mcp-universal/YYYY-MM/` for images. Change the output folder in **Settings**.
- Clients share settings by default. Set `IMAGEGEN_DATA` to an absolute data directory in both the client environment and terminal to select a profile. For independent key storage, also set a distinct `IMAGEGEN_KEYRING_SERVICE` per profile.
- Saved keys use ChaCha20-Poly1305 with a master key in Windows Credential Manager, macOS Keychain or Secret Service. Without a password store, `secrets.json` contains plaintext keys. Keep the data folder private. `IMAGEGEN_API_KEY` overrides stored keys for **all** image API backends with authentication enabled; prefer per-backend keys.
- The setup page binds to `127.0.0.1`. Keep its tokenized URL private. Use `setup --no-open` to print it without launching a browser.
- Approve file access only for images you intend to share. Previews go to your MCP client and may reach its model provider. Generation prompts and edit inputs go to the selected backend. Model and engine installation can contact Hugging Face, GitHub and AMD.
- To disconnect, remove the MCP entry or plugin from your client. To delete shared server data, close other clients and use **Settings → Clear server data** first. Keep pictures and externally managed models outside the server's data directory.

## Build from source

Use stable Rust for the server and Node.js 22.15+ for packaging and smoke checks.

```sh
cargo build --release --locked
node scripts/check.mjs
node scripts/smoke.mjs
node scripts/pack.mjs
node scripts/smoke.mjs --mcpb dist/release/imagegen-mcp-universal.mcpb
```

The executable is in `target/release/`. Packaging writes standalone ZIPs and an MCP bundle to `dist/release/`, plus a local plugin marketplace in `dist/`. CI combines builds across platforms, including both macOS architectures. Run `imagegen-mcp-universal --help` for CLI commands.

## Credits and license

[stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp), [Qwen-Image](https://huggingface.co/Qwen), [Z-Image](https://huggingface.co/Tongyi-MAI) and [Geist](https://github.com/vercel/geist-font) ([SIL Open Font License](web/OFL.txt)). The server is [MIT licensed](LICENSE).
