use jni::objects::{JObject, JString};
use jni::JNIEnv;

// Modul internal yang akan kita buat nanti
mod injector;
mod frequency;

#[no_mangle]
pub extern "system" fn Java_com_gpu_optimizer_MainActivity_nativeOptimize(
    mut env: JNIEnv,
    _object: JObject,
    package_name: JString,
) {
    let pkg: String = match env.get_string(&package_name) {
        Ok(package_name) => package_name.into(),
        Err(error) => {
            eprintln!("Rust: Gagal membaca package name: {error}");
            return;
        }
    };

    println!("Rust: Menjalankan optimasi untuk package: {}", pkg);
    
    // Panggil fungsi injektor untuk cek process dan lock GPU
    if injector::start_monitoring(pkg) {
        frequency::lock_gpu_performance();
        println!("Rust: GPU berhasil dikunci untuk PUBG!");
    } else {
        println!("Rust: Gagal mendeteksi package name.");
    }
}
