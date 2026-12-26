enable_service() {
	if [ -d "$ROOTFS/etc/sv/$1" ]; then
		ln -sfn "/etc/sv/$1" "$ROOTFS/etc/runit/runsvdir/default/$1"
	else
		warn "service $1 is not in the image (/etc/sv/$1); skipped"
	fi
}
disable_service() {
	rm -f "$ROOTFS/etc/runit/runsvdir/default/$1"
}
