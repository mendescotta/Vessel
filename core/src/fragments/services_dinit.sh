enable_service() {
	local d
	mkdir -p "$ROOTFS/etc/dinit.d/boot.d"
	for d in /etc/dinit.d /usr/lib/dinit.d; do
		if [ -e "$ROOTFS$d/$1" ]; then
			ln -sfn "$d/$1" "$ROOTFS/etc/dinit.d/boot.d/$1"
			return 0
		fi
	done
	warn "service $1 is not in the image (/etc/dinit.d or /usr/lib/dinit.d); skipped"
}
disable_service() {
	rm -f "$ROOTFS/etc/dinit.d/boot.d/$1"
}
