cp /usr/share/limine/limine-uefi-cd.bin "$ISODIR/boot/limine/"
mkdir -p "$ISODIR/EFI/BOOT"
cp /usr/share/limine/BOOTX64.EFI "$ISODIR/EFI/BOOT/BOOTX64.EFI"
