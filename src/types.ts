// types.ts - Simplified TypeScript type definitions for audio testing

export interface RunningApp {
  pid: number;
  name: string;
  bundle_id: string;
  audio_active: boolean;
  object_id: number;
}

export interface AudioPermissionStatus {
  status: 'authorized' | 'denied' | 'undetermined' | 'unknown';
  message?: string;
}

export interface AudioDevice {
  id: string;
  name: string;
  is_default: boolean;
  device_type: 'input' | 'output';
}

export interface RecordingInfo {
  duration: number;
  file_path?: string;
  size_bytes?: number;
  format?: string;
}