# Build the release binary and install it in `target` (default: ~/bin).
install target="$HOME/bin":
    cargo build --release
    install -Dm755 target/release/sgg "{{target}}/sgg"
