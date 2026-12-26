make_efi_image() { # <image> <staging dir>
	local img="$1" dir="$2" size_kb
	size_kb=$(( $(du -sk "$dir" | cut -f1) * 11 / 10 + 2048 ))
	rm -f "$img"
	mkfs.vfat -C "$img" "$size_kb" >/dev/null
	mcopy -s -i "$img" "$dir"/* ::/
}
