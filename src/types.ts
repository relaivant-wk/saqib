// types.ts - TypeScript type definitions for demo

export interface DemoConfiguration {
  speaker_a_name: string;
  speaker_b_name: string;
  website_url: string;
  our_company_domain: string;
  call_scenario: string;
  known_information: string[];
  meeting_start_minutes: number;
  include_pre_meeting: boolean;
  include_in_meeting: boolean;
  include_post_meeting: boolean;
}

export interface StateInfo {
  current_state: DemoState;
  demo_configured: boolean;
  meeting_active: boolean;
  transcript_active: boolean;
  zoom_detected: boolean;
  screenshot_count: number;
}

export type DemoState = 
  | "DemoConfiguration"
  | "Default" 
  | "PreMeeting"
  | "InMeeting"
  | "PostMeetingWaitingUser"
  | "PostMeetingReview";

export interface MeetingData {
  id: string;
  title: string;
  start_time: string;
  end_time: string;
  attendees: string[];
  zoom_detected: boolean;
  transcript_active: boolean;
}

export interface CustomerData {
  name: string;
  company: string;
  deal_stage: string;
  last_interaction: string;
  pain_points: string[];
  budget?: string;
}

export interface TranscriptionData {
  speaker_a_text: string;
  speaker_b_text: string;
  sentiment: string;
  key_topics: string[];
  questions: string[];
  recommendations: string[];
}