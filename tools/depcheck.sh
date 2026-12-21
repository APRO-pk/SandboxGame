#!/usr/bin/env bash
# The simulation crates must never depend on Tauri, wgpu or any network crate
# (stack doc, section 4). This keeps them testable, identical on the server, and
# free of anything that could make a replay differ between machines.
#
# Usage: tools/depcheck.sh [crate ...]   (default: the four simulation crates)
set -euo pipefail
cd "$(dirname "$0")/.."

crates=("$@")
if [ ${#crates[@]} -eq 0 ]; then
  crates=(sandbox-core sandbox-orbits sandbox-chem sandbox-bench sandbox-formats sandbox-parts sandbox-sim sandbox-class sandbox-vehicles sandbox-game sandbox-script sandbox-explore)
fi

# Whole crate names, matched exactly.
forbidden='^(tauri|tauri-[a-z-]+|wry|tao|winit|wgpu|wgpu-[a-z-]+|naga|reqwest|hyper|hyper-[a-z-]+|axum|tokio|ureq|isahc|curl|surf|h2|quinn|rustls|native-tls|sandbox-render|sandbox-server|sandbox-desktop|sandbox-tokens)$'

status=0
for c in "${crates[@]}"; do
  found=$(cargo tree -p "$c" -e normal,build --prefix none --format '{p}' 2>/dev/null \
    | awk '{print $1}' | sort -u | grep -E "$forbidden" || true)
  if [ -n "$found" ]; then
    echo "FAIL $c depends on: $(echo "$found" | tr '\n' ' ')"
    status=1
  else
    echo "ok   $c"
  fi
done

# The determinism clippy rules must be the same file in every simulation crate.
for c in orbits chem bench formats parts sim class vehicles game script explore; do
  if ! cmp -s crates/core/clippy.toml "crates/$c/clippy.toml"; then
    echo "FAIL crates/$c/clippy.toml differs from crates/core/clippy.toml"
    status=1
  fi
done
[ $status -eq 0 ] && echo "ok   clippy.toml identical in all simulation crates"
exit $status
