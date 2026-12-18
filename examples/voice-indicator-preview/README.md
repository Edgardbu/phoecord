# UserVoiceShow preview

Run from the PhoeCord checkout on Windows with Rust and the x64 Visual Studio Build Tools configured.

~~~powershell
cargo run --manifest-path examples/voice-indicator-preview/Cargo.toml --locked
~~~

Maya starts in Demo / #Studio and Eli starts out of voice. Hover over Maya's speaker icon to see the channel name, and click it to open that channel in the preview. Use **Back to members** and **Simulate Maya moving or leaving** to move her to #Lounge, remove the speaker, and return her to #Studio. The preview uses the built-in UserVoiceShow model with synthetic events, and runs without Discord.
