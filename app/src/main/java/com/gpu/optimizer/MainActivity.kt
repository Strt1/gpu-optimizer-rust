package com.gpu.optimizer

import android.os.Bundle
import android.widget.*
import androidx.appcompat.app.AppCompatActivity
import android.util.Log

class MainActivity : AppCompatActivity() {

    // Deklarasi fungsi native dari Rust
    external fun nativeOptimize(packageName: String)

    companion object {
        init {
            System.loadLibrary("gpu_optimizer_rust")
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val inputPackage = findViewById<EditText>(R.id.inputPackage)
        val btnOptimize = findViewById<Button>(R.id.btnOptimize)
        val statusText = findViewById<TextView>(R.id.statusText)

        btnOptimize.setOnClickListener {
            val pkg = inputPackage.text.toString()
            if (pkg.isNotEmpty()) {
                try {
                    // Memanggil logic Rust
                    nativeOptimize(pkg)
                    statusText.text = "Status: Optimizing $pkg... Please check KernelSU logs."
                } catch (e: Exception) {
                    statusText.text = "Error: ${e.message}"
                }
            } else {
                Toast.makeText(this, "Masukkan package name dulu!", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
