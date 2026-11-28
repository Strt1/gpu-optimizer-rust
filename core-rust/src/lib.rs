use jni::JNIEnv;
use jni::objects::JString;

// Modul internal yang akan kita buat nanti
mod injector;
mod frequency;

#[no_mangle]
pub extern "C" fn Java_com_gpu_optimizer_MainActivity_nativeOptimize(
    env: JNIEnv, 
    _class: jclass, 
    package_name: JString
) {
    // Mengambil string package name dari Java
    let pkg: String = env.exception().map(|_| "".to_string()).unwrap_or_else(|| {
        let s: java.lang.String = package_name.into();
        s.to_string()
    });

    println!("Rust: Menjalankan optimasi untuk package: {}", pkg);
    
    // Panggil fungsi injektor untuk cek process dan lock GPU
    if injector::start_monitoring(pkg) {
        frequency::lock_gpu_performance();
        println!("Rust: GPU berhasil dikunci untuk PUBG!");
    } else {
        println!("Rust: Gagal mendeteksi package name.");
    }
}
