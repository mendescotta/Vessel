[ "$missing" -eq 0 ] || die "install the missing host packages and re-run"
free_dir="$WORK"
while [ ! -d "$free_dir" ]; do free_dir="$(dirname "$free_dir")"; done
free_gb=$(df --output=avail -BG "$free_dir" | tail -1 | tr -dc 0-9)
[ "${free_gb:-0}" -ge 10 ] || die "need at least 10 GiB free under $free_dir (have ${free_gb:-0} GiB)"
