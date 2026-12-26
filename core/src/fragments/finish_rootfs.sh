# -y saved the signing key of every repository used above; the image trusts only Void's.
find "$ROOTFS/var/db/xbps/keys" -name '*.plist' ! -name "$VOID_KEY.plist" -delete
mount_chroot
cp /etc/resolv.conf "$ROOTFS/etc/resolv.conf"
chroot "$ROOTFS" xbps-reconfigure -fa
