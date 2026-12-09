#!/bin/sh
# T175 real run (the owner's): what `claude mcp add-json|remove --scope project` writes, on a throwaway repo with a
# throwaway HOME and CLAUDE_CONFIG_DIR. Never touches your real repos or Claude config. Prints .mcp.json after each step
# and every file that changed under the throwaway folder. Run: sh tasks/T175_real_claude.sh
set -u
C=$(command -v claude || echo "$HOME/.local/bin/claude")
S=$(mktemp -d)
mkdir -p "$S/home/.cfg" "$S/my repo/-r"
cd "$S/my repo/-r" || exit 1
step() {
  touch "$S/stamp"; sleep 1
  HOME="$S/home" CLAUDE_CONFIG_DIR="$S/home/.cfg" PATH=/usr/bin:/bin "$C" "$@" </dev/null
  echo "exit $?  ($*)"
  echo "--- .mcp.json:"; cat .mcp.json 2>/dev/null; echo
  echo "--- changed files:"; (cd "$S" && find . -type f -newer stamp | sort)
}
step mcp add-json easy-ui '{"type":"http","url":"http://localhost:8765/mcp"}' --scope project
step mcp add-json easy-memory '{"type":"stdio","command":"/x/easy-memory","args":["serve"]}' --scope project
step mcp remove easy-ui --scope project
step mcp remove easy-memory --scope project
echo "throwaway folder: $S"
