#!/bin/sh
set -eu
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tar -xzf "target/package/helixtex-$version.crate" -C "$tmp"
for file in LICENSE LICENSE-KaTeX LICENSE-RaTeX LICENSE-Unicode NOTICE src/commands.txt \
    src/package/assets/README.md src/package/assets/mhchem.sty \
    src/package/assets/helixtex.tex src/package/assets/lppl-1-3c.txt; do
    cmp "$file" "$tmp/helixtex-$version/$file"
done
mkdir "$tmp/src"
printf '[package]\nname="consumer"\nversion="0.1.0"\nedition="2024"\n[dependencies]\nhelixtex={path="helixtex-%s"}\n' "$version" > "$tmp/Cargo.toml"
# Run the README as a standalone binary, without rustdoc preprocessing.
sed -n '/^```rust$/,/^```$/ { /^```/!p; }' "$tmp/helixtex-$version/README.md" > "$tmp/src/main.rs"
output=$(cargo run --quiet --manifest-path "$tmp/Cargo.toml" --offline)
test "$output" = "mathord, atom, genfrac"
# Compile the integration guide against the packaged public API.
cp "$tmp/helixtex-$version/docs/GUIDE.md" "$tmp/GUIDE.md"
printf '%s\n' '#![doc = include_str!("../GUIDE.md")]' > "$tmp/src/lib.rs"
cp -r tests "$tmp/tests"
cargo test --manifest-path "$tmp/Cargo.toml" --offline
