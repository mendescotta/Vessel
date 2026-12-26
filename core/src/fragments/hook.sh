info "Running post-rootfs hook"
install -Dm755 "$HERE/hooks/post_rootfs.sh" "$ROOTFS/tmp/vessel-post-rootfs.sh"
chroot "$ROOTFS" /bin/sh /tmp/vessel-post-rootfs.sh
rm -f "$ROOTFS/tmp/vessel-post-rootfs.sh"
