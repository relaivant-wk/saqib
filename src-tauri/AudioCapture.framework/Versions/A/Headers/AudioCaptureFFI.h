//
//  AudioCaptureFFI.h
//  AudioCapture
//
//  Created by Saqib Omer on 10/10/2025.
//  GitHub: https://github.com/saqibomer
//
#import <Foundation/Foundation.h>
#import <AudioCapture/AudioCapture.h> 

#ifdef __cplusplus
extern "C" {
#endif

/// Request audio recording permission
/// Returns 0 = Unknown, 1 = Denied, 2 = Authorized
int request_audio_permission(void);

/// Activate a ProcessTap for a given PID and AudioObjectID
void *create_process_tap(pid_t pid, AudioObjectID objectID, bool mute);

/// Start capturing on a ProcessTap instance
void start_capturing(void *tapPtr);

/// Invalidate and free ProcessTap instance
void invalidate_process_tap(void *tapPtr);

/// List running apps as JSON string
const char *list_running_apps(void);

#ifdef __cplusplus
}
#endif

