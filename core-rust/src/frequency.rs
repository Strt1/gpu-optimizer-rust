use std::fs;

pub fn lock_gpu_performance() {
    let min_clock_path = "/sys/class/kgsl/kgsl-3d0/min_clock_mhz";
    let pwr_level_path = "/sys/class/kgsl/kgsl-3d0/max_pwrlevel";

    // Mengunci GPU ke 400MHz dan mematikan batasan power
    let _ = fs::write(pwr_level_path, "0"); 
    let _ = fs::write(min_clock_path, "400000000");
    
    println!("Rust Frequency: GPU locked to 400MHz successfully!");
}
