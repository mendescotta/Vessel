# The cache only holds the .xbps files downloaded for this build; shipping it roughly doubles the image.
if [ -d "$ROOTFS/var/cache/xbps" ]; then
	find "$ROOTFS/var/cache/xbps" -mindepth 1 -delete
fi
