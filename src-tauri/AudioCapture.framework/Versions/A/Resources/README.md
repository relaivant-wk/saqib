# AudioCapture Library

## Overview

**AudioCapture** is a lightweight macOS library that provides a C-compatible API to list running applications.  
It is designed to be used in other applications, including Rust programs, via FFI.  

The framework exposes a single C function:

```c
const char *listRunningApps(void);
```
* Returns a JSON string containing all running applications with their name, bundle identifier, and process ID.
* The caller is responsible for freeing the returned string using free().

# Directory Structure

AudioCapture-client/
* include/
    * AudioCapture.h <- Umbrella header
    * CaptureApps.h <- Contains listRunningApps() declaration
* lib/
        * libAudioCapture.dylib <- Compiled dynamic library
* README.md

# Installation
1. Copy the include/ and lib/ folders to your project.
2. Add the header search path to your project:
```
/path/to/AudioCapture-client/include
```
3. Add the dynamic library to your project:
``` /path/to/AudioCapture-client/lib/libAudioCapture.dylib ```

4. Ensure the dynamic linker can find libAudioCapture.dylib at runtime. For Rust:
```export DYLD_LIBRARY_PATH=/path/to/AudioCapture-client/lib```

# Permissions
* Framework required ``` NSAudioCaptureUsageDescription ```
Add or update info.plist to add ``` NSAudioCaptureUsageDescription ```
``` 
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>NSAudioCaptureUsageDescription</key>
    <string>Please allow access in order to capture audio from other apps.</string>
</dict>
</plist>
```

# Usage in Rust
```
use std::ffi::CStr;
use std::os::raw::c_char;

#[link(name = "AudioCapture", kind = "dylib")]
extern "C" {
    fn listRunningApps() -> *mut c_char;
}

fn main() {
    unsafe {
        let ptr = listRunningApps();
        let json = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        println!("Running apps JSON: {}", json);
        libc::free(ptr as *mut libc::c_void);
    }
}

```
The returned string is in JSON format, for example:
```
[
  {"name": "Safari", "bundleIdentifier": "com.apple.Safari", "pid": 1234},
  {"name": "Music", "bundleIdentifier": "com.apple.Music", "pid": 5678}
]

```

