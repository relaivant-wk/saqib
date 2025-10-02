// tauriService.ts - Service layer for Tauri command calls

import { invoke } from '@tauri-apps/api/core';
import { DemoConfiguration, StateInfo, MeetingData, CustomerData, TranscriptionData } from '../types';

export class TauriService {
  // Demo configuration commands
  static async configureDemoNow(config: DemoConfiguration): Promise<string> {
    return invoke('configure_demo', {
      speakerAName: config.speaker_a_name,
      speakerBName: config.speaker_b_name,
      websiteUrl: config.website_url,
      ourCompanyDomain: config.our_company_domain,
      callScenario: config.call_scenario,
      knownInformation: config.known_information,
      meetingStartMinutes: config.meeting_start_minutes,
      includePreMeeting: config.include_pre_meeting,
      includeInMeeting: config.include_in_meeting,
      includePostMeeting: config.include_post_meeting,
    });
  }

  static async startDemo(): Promise<string> {
    return invoke('start_demo');
  }

  static async getDemoConfiguration(): Promise<DemoConfiguration> {
    return invoke('get_demo_configuration');
  }

  static async validateDemoConfig(config: DemoConfiguration): Promise<string> {
    return invoke('validate_demo_config', {
      speakerAName: config.speaker_a_name,
      speakerBName: config.speaker_b_name,
      websiteUrl: config.website_url,
      ourCompanyDomain: config.our_company_domain,
      callScenario: config.call_scenario,
      knownInformation: config.known_information,
      meetingStartMinutes: config.meeting_start_minutes,
      includePreMeeting: config.include_pre_meeting,
      includeInMeeting: config.include_in_meeting,
      includePostMeeting: config.include_post_meeting,
    });
  }

  static async newDemoConfiguration(): Promise<string> {
    return invoke('new_demo_configuration');
  }

  // State management commands
  static async getDemoState(): Promise<StateInfo> {
    return invoke('get_demo_state');
  }

  static async forceDemoState(state: string): Promise<string> {
    return invoke('force_demo_state', { newState: state });
  }

  // Meeting simulation commands
  static async startPreMeetingDemo(meetingTitle: string, customerName: string): Promise<string> {
    return invoke('start_pre_meeting_demo', { meetingTitle, customerName });
  }

  static async startMeetingDemo(): Promise<string> {
    return invoke('start_meeting_demo');
  }

  static async endMeetingDemo(): Promise<string> {
    return invoke('end_meeting_demo');
  }

  static async showReviewDemo(): Promise<string> {
    return invoke('show_review_demo');
  }

  static async resetDemo(): Promise<string> {
    return invoke('reset_demo');
  }

  // Data access commands
  static async getMeetingData(): Promise<MeetingData | null> {
    return invoke('get_meeting_data');
  }

  static async getCustomerData(): Promise<CustomerData | null> {
    return invoke('get_customer_data');
  }

  static async getTranscriptionData(): Promise<TranscriptionData | null> {
    return invoke('get_transcription_data');
  }

  // Demo simulation commands
  static async updateTranscriptionDemo(speakerA: string, speakerB: string): Promise<string> {
    return invoke('update_transcription_demo', { speakerA, speakerB });
  }

  static async captureScreenshotDemo(context: string): Promise<string> {
    return invoke('capture_screenshot_demo', { context });
  }

  // AI Analysis commands
  static async initializeAiModels(): Promise<string> {
    return invoke('initialize_ai_models');
  }

  static async checkAiModels(): Promise<string> {
    return invoke('check_ai_models');
  }

  static async analyzeProspect(config: DemoConfiguration): Promise<any> {
    const result = await invoke('analyze_prospect', { config });
    return JSON.parse(result as string);
  }

  static async analyzeCompany(companyDomain: string): Promise<any> {
    const result = await invoke('analyze_company', { companyDomain });
    return JSON.parse(result as string);
  }

  static async findSuccessStories(companyDomain: string, prospectPersonaJson: string): Promise<any> {
    const result = await invoke('find_success_stories', { companyDomain, prospectPersonaJson });
    return JSON.parse(result as string);
  }

  static async generatePricing(companyDomain: string): Promise<any> {
    const result = await invoke('generate_pricing', { companyDomain });
    return JSON.parse(result as string);
  }

  static async runCompleteAnalysis(config: DemoConfiguration): Promise<any> {
    const result = await invoke('run_complete_analysis', { config });
    return JSON.parse(result as string);
  }

  // Window management methods
  static async openCompactWindow(): Promise<void> {
    return invoke('open_compact_window');
  }

  static async restoreMainWindow(): Promise<void> {
    return invoke('restore_main_window');
  }

  static async updateCompactWindowTitle(title: string): Promise<void> {
    return invoke('update_compact_window_title', { title });
  }

  // Demo settings management
  static async saveDemoSettings(aiContent?: string): Promise<string> {
    return invoke('save_demo_settings', { aiContent });
  }

  static async loadDemoSettings(): Promise<string> {
    return invoke('load_demo_settings');
  }

  static async checkDemoSettingsExists(): Promise<boolean> {
    return invoke('check_demo_settings_exists');
  }

  // Window monitoring methods
  static async startWindowMonitoring(): Promise<string> {
    return invoke('start_window_monitoring');
  }

  static async stopWindowMonitoring(): Promise<string> {
    return invoke('stop_window_monitoring');
  }

  static async getFocusedWindow(): Promise<any> {
    return invoke('get_focused_window');
  }

  static async transitionToMeeting(): Promise<string> {
    return invoke('transition_to_meeting_window');
  }

  // Audio recording commands
  static async startAudioRecording(): Promise<string> {
    return invoke('start_audio_recording');
  }

  static async stopAudioRecording(): Promise<string> {
    return invoke('stop_audio_recording');
  }

  static async getTranscript(): Promise<any[]> {
    return invoke('get_transcript');
  }

  static async clearTranscript(): Promise<string> {
    return invoke('clear_transcript');
  }

  static async preloadWhisperModel(): Promise<string> {
    return invoke('preload_whisper_model_command');
  }
}