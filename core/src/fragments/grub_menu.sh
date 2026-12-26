mkdir -p "$ISODIR/boot/grub"
{
	echo "set timeout=5"
	echo "set default=0"
	echo "search --no-floppy --label --set=root $LABEL"
	echo "menuentry \"$MENU_TITLE\" {"
	echo "	linux /boot/vmlinuz $CMDLINE"
	echo "	initrd /boot/initrd"
	echo "}"
	if [ -n "$CMDLINE_RAM" ]; then
		echo "menuentry \"$MENU_TITLE (copy to RAM)\" {"
		echo "	linux /boot/vmlinuz $CMDLINE_RAM"
		echo "	initrd /boot/initrd"
		echo "}"
	fi
} > "$ISODIR/boot/grub/grub.cfg"
