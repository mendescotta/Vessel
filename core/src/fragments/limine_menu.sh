{
	echo "timeout: 5"
	echo
	echo "/$MENU_TITLE"
	echo "    protocol: linux"
	echo "    path: boot():/boot/vmlinuz"
	echo "    cmdline: $CMDLINE"
	echo "    module_path: boot():/boot/initrd"
	if [ -n "$CMDLINE_RAM" ]; then
		echo
		echo "/$MENU_TITLE (copy to RAM)"
		echo "    protocol: linux"
		echo "    path: boot():/boot/vmlinuz"
		echo "    cmdline: $CMDLINE_RAM"
		echo "    module_path: boot():/boot/initrd"
	fi
} > "$ISODIR/boot/limine/limine.conf"
