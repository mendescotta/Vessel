set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK="${WORK:-$HERE/work}"
if [ "${WORK#/}" = "$WORK" ]; then WORK="$PWD/$WORK"; fi
while [ "$WORK" != / ] && [ "${WORK%/}" != "$WORK" ]; do WORK="${WORK%/}"; done
ROOTFS="$WORK/rootfs"
ISODIR="$WORK/iso"
OUT="${OUT:-$HERE/out}"
