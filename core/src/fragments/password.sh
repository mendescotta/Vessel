printf 'root:%s\n' "$LIVE_ROOT_PASSWORD" | chroot "$ROOTFS" chpasswd -c SHA512
touch "$ROOTFS/etc/vessel-root-password-set"
unset LIVE_ROOT_PASSWORD
