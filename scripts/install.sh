#!/usr/bin/env bash
# Install ZEROFRAME for the current user: binary, launcher, icon, entry.
#
#   ./scripts/install.sh            # build release + install
#   ./scripts/install.sh --no-build # install whatever is already built
#
# The desktop entry always goes through zeroframe-launch, which sets up
# the Wayland context before exec'ing the binary. Never point the entry straight at the binary.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin_dir="${HOME}/.local/bin"
app_dir="${HOME}/.local/share/applications"
icon_dir="${HOME}/.local/share/icons/hicolor/64x64/apps"

if [[ "${1:-}" != "--no-build" ]]; then
    echo "building release…"
    cargo build --locked --release --manifest-path "${repo}/Cargo.toml" -p harness-app
fi

binary="${repo}/target/release/zeroframe"
if [[ ! -x "${binary}" ]]; then
    echo "error: ${binary} not found — run without --no-build first" >&2
    exit 1
fi

mkdir -p "${bin_dir}" "${app_dir}" "${icon_dir}"
install -m 0755 "${binary}" "${bin_dir}/zeroframe"

install -m 0755 "${repo}/scripts/mcp/aura_gamedev_mcp.py" "${bin_dir}/zeroframe-gamedev"
install -m 0755 "${repo}/scripts/mcp/aura_unity_mcp.py" "${bin_dir}/zeroframe-unity"
install -m 0755 "${repo}/scripts/mcp/aura_blender_mcp.py" "${bin_dir}/zeroframe-blender"
skills_dir="${HOME}/.local/share/zeroframe/skills"
for source in "${repo}"/skills/*/SKILL.md; do
    [[ -f "${source}" ]] || continue
    relative="${source#"${repo}/skills/"}"
    target="${skills_dir}/${relative}"
    install -D -m 0644 "${source}" "${target}"
done

cat > "${bin_dir}/zeroframe-launch" <<LAUNCHER
#!/usr/bin/env bash
# ZEROFRAME launcher — ensures correct Wayland/X context.
export PATH="${bin_dir}:\$PATH"
exec "${bin_dir}/zeroframe" "\$@"
LAUNCHER
chmod 0755 "${bin_dir}/zeroframe-launch"

install -m 0644 "${repo}/assets/icon.png" "${icon_dir}/zeroframe.png"
install -m 0644 "${repo}/assets/zeroframe.desktop" "${app_dir}/zeroframe.desktop"

# Refresh caches; absence of either tool is fine.
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${app_dir}" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "installed:"
echo "  ${bin_dir}/zeroframe"
echo "  ${bin_dir}/zeroframe-launch"
echo "  ${app_dir}/zeroframe.desktop"
echo "  ${icon_dir}/zeroframe.png"

case ":${PATH}:" in
    *":${bin_dir}:"*) ;;
    *)
        echo
        echo "note: ${bin_dir} is not on PATH — add it, or run ${bin_dir}/zeroframe-launch"
        ;;
esac
