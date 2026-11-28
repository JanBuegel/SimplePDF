#!/usr/bin/env bash
# Builds the Blattwerk Flatpak, the same way locally and in CI.
#
#   packaging/flatpak/build.sh            -> dist/blattwerk-<version>-linux-x86_64.flatpak
#   packaging/flatpak/build.sh --install  also installs it for the current user
#   packaging/flatpak/build.sh --vendor-only  only fetches the crates (CI builds with
#                                             flatpak-github-actions)
#
# Needs flatpak-builder (or the Flatpak org.flatpak.Builder), org.freedesktop.Sdk and
# org.freedesktop.Sdk.Extension.rust-stable in the branch of the manifest, from Flathub.
# The runtimes are not installed by this script; with flatpak-builder on the PATH, pass
# FLATPAK_INSTALL_DEPS=1 to let it install them from Flathub (CI does).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
app_id=io.github.janbuegel.Blattwerk
manifest="$here/$app_id.yml"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
bundle="$root/dist/blattwerk-$version-linux-x86_64.flatpak"

if command -v flatpak-builder >/dev/null; then
  builder=(flatpak-builder)
else
  # Without FLATPAK_USER_DIR the sandboxed builder looks for SDKs in ~/.var/app/org.flatpak.Builder
  # instead of the user installation.
  builder=(flatpak run --no-documents-portal --env=FLATPAK_USER_DIR="$HOME/.local/share/flatpak"
    --command=flatpak-builder org.flatpak.Builder)
fi
deps=()
[[ ${FLATPAK_INSTALL_DEPS:-} == 1 ]] && deps=(--install-deps-from=flathub)

# Fetch the crates up front; the Flatpak build runs without network.
mkdir -p "$here/.build"
(cd "$root" && cargo vendor --locked packaging/flatpak/.build/vendor) > "$here/.build/cargo-config.toml"
[[ ${1:-} == --vendor-only ]] && exit 0

"${builder[@]}" --user "${deps[@]}" --force-clean --repo="$here/.repo" \
  --state-dir="$root/.flatpak-builder" "$here/.app" "$manifest"
mkdir -p "$root/dist"
flatpak build-bundle "$here/.repo" "$bundle" "$app_id"
echo "Built: $bundle"

# Install with the system's flatpak, not `flatpak-builder --install`: when the builder runs as a
# Flatpak itself, its /app/bin/flatpak would end up in the exported desktop file.
if [[ ${1:-} == --install ]]; then
  flatpak install --user --reinstall -y "$bundle"
fi
