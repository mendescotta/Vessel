case "$WORK" in
	"" | / | /home | /root | "$HERE") die "refusing to use WORK=$WORK as the scratch directory" ;;
esac
# Only ever wipe a folder this script created (marked with .vessel-work).
if [ -d "$WORK" ] && [ ! -e "$WORK/.vessel-work" ] && [ -n "$(ls -A "$WORK")" ]; then
	die "refusing to wipe $WORK: not a vessel scratch folder (no .vessel-work); remove it yourself or set WORK elsewhere"
fi
umount_chroot
if awk -v w="$WORK" '$2 == w || index($2, w "/") == 1 { found = 1 } END { exit !found }' /proc/mounts; then
	die "something is still mounted under $WORK; unmount it before rebuilding"
fi
rm -rf "$WORK"
mkdir -p "$ROOTFS/var/db/xbps/keys" "$ROOTFS/etc/xbps.d" "$ISODIR/boot" "$OUT"
touch "$WORK/.vessel-work"
# Kernel package triggers run dracut during the initial install transaction.
printf 'KEYMAP=%s\n' "$LIVE_KEYMAP" > "$ROOTFS/etc/vconsole.conf"
printf 'LANG=%s\n' "$LIVE_LOCALE" > "$ROOTFS/etc/locale.conf"
# Only the official Void signing key is pre-trusted in the image (it signs the
# main, nonfree, multilib and multilib/nonfree repositories); other keys on the
# host (third-party repos) are not copied. Pinned by fingerprint, not by the
# signer name a key declares for itself.
VOID_KEY="60:ae:0c:d6:f0:95:17:80:bc:93:46:7a:89:af:a3:2d"
[ -f "/var/db/xbps/keys/$VOID_KEY.plist" ] || die "official Void signing key $VOID_KEY not in /var/db/xbps/keys; run xbps-install -S once on this host"
cp -a "/var/db/xbps/keys/$VOID_KEY.plist" "$ROOTFS/var/db/xbps/keys/"
