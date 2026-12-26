rm -rf "$WORK/efi-grub"
mkdir -p "$WORK/efi-grub/EFI/BOOT"
grub-mkstandalone -O x86_64-efi -o "$WORK/efi-grub/EFI/BOOT/BOOTX64.EFI" \
	"boot/grub/grub.cfg=$ISODIR/boot/grub/grub.cfg"
make_efi_image "$ISODIR/boot/grub/efiboot.img" "$WORK/efi-grub"
