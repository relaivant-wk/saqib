fn main() {
    tauri_build::build();
    
    // Link AudioCapture framework for macOS
    #[cfg(target_os = "macos")]
    {
        // Get the current directory where AudioCapture.framework is located
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        
        // Add framework search path (directory containing the .framework)
        println!("cargo:rustc-link-search=framework={}", manifest_dir);
        
        // Link the AudioCapture framework
        println!("cargo:rustc-link-lib=framework=AudioCapture");
        
        // Link required system frameworks
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rustc-link-lib=framework=AudioToolbox");
        
        // Tell Cargo to re-run the build script if the framework changes
        let framework_path = format!("{}/AudioCapture.framework", manifest_dir);
        println!("cargo:rerun-if-changed={}", framework_path);
        
        // Tell Cargo to re-run if Info.plist or entitlements change
        println!("cargo:rerun-if-changed=Info.plist");
        println!("cargo:rerun-if-changed=Entitlements.plist");
    }
}
