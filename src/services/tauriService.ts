// tauriService.ts - Simplified service layer for audio-only Tauri commands

import { invoke } from '@tauri-apps/api/core';

interface RunningApp {
  pid: number;
  name: string;
  bundle_id: string;
  audio_active: boolean;
  object_id: number;
}

export class TauriService {
  // AudioCapture framework commands
  static async requestAudioPermission(): Promise<string> {
    return invoke('request_audio_permission');
  }

  static async requestMicrophonePermission(): Promise<string> {
    return invoke('request_microphone_permission_cmd');
  }

  static async getCapturableApps(): Promise<RunningApp[]> {
    return invoke('get_capturable_apps');
  }

  static async testAudioCapture(app?: RunningApp): Promise<string> {
    return invoke('test_audio_capture', { app });
  }
}