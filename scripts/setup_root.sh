#!/system/bin/sh
# Pastikan akses root tersedia
su -c "chmod 644 /sys/class/kgsl/kgsl-3d0/min_clock_mhz"
su -c "chmod 644 /sys/class/kgsl/kgsl-3d0/max_pwrlevel"
echo "Root permissions for GPU frequency files have been set."
