# Keep the complete xbps download cache in the live image for offline installs.
[ -n "$(find "$ROOTFS/var/cache/xbps" -maxdepth 1 -type f -name '*.xbps' -print -quit)" ] || die "package cache is empty; cannot build the offline ISO"
