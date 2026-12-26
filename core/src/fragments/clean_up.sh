rm -f "$ROOTFS/etc/resolv.conf"
# Package scripts left the build root's machine-id; vmklive gives each live boot its own.
rm -f "$ROOTFS/etc/machine-id" "$ROOTFS/var/lib/dbus/machine-id"
umount_chroot
