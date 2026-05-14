# Zellij Exit Fullscreen Plugin

A Zellij plugin that implements an "exit fullscreen" operator. It exits
fullscreen mode if it's currently active, and does nothing otherwise.

100% Vibecoded.

## How to use

### Build

```bash
cargo build --release
```

The compiled plugin will be at `target/wasm32-wasip1/release/zellij-exit-fullscreen.wasm`.

### Setup (recommended)

Substitute `<ABSOLUTE_PATH>` below with the absolute path to the directory
containing the built `.wasm` on your machine (tilde expansion in `file:`
URLs is not reliable, so use a full path).

In `~/.config/zellij/config.kdl`:

1. Define an alias so you don't have to repeat the full URL:
   ```kdl
   plugins {
       // ... existing aliases
       exit-fullscreen location="file:<ABSOLUTE_PATH>/zellij-exit-fullscreen.wasm"
   }
   ```
   Changes to `plugins {}` only take effect after a full server restart
   (`zellij ka`, then start a new session).

2. Preload the plugin in the background so the keybinding is instant.
   Without this, the first invocation pays the WASM compile cost and may
   exceed Zellij's 1s pipe timeout:
   ```kdl
   load_plugins {
       // ... whatever else you already have here
       exit-fullscreen
   }
   ```

3. Bind a key. The example below assumes you live in `locked` mode and
   want the binding to fire from there and return to `locked` afterwards:
   ```kdl
   keybinds {
       normal {
           bind "Ctrl x" {
               MessagePlugin "exit-fullscreen";
               SwitchToMode "locked";
           }
       }
       // assumes you also have a binding to enter `normal` mode, e.g.:
       // locked { bind "Ctrl s" { SwitchToMode "normal"; } }
   }
   ```

   **Watch out for the trailing `;`** after each action inside `bind { }`.
   Without it the parser silently turns the binding into a no-op (Zellij is
   stricter than KDL itself here).

### Triggering from the CLI

From inside an existing session you can also trigger the plugin manually:

```bash
zellij pipe --plugin exit-fullscreen --name trigger
```
