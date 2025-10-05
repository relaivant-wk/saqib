// CompactDemoView.tsx - Compact demo window for displaying meeting state and AI content

import React, { useState, useEffect } from 'react';
import { TauriService } from '../services/tauriService';
import { listen } from '@tauri-apps/api/event';
import { PostMeetingSummaryView } from './PostMeetingSummaryView';

interface CompactDemoViewProps {}

export const CompactDemoView: React.FC<CompactDemoViewProps> = () => {
  const [currentState, setCurrentState] = useState<string>('PreMeeting');
  const [aiContent, setAiContent] = useState<any>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [showMeetingWarning, setShowMeetingWarning] = useState(false);
  const [isWaitingForZoom, setIsWaitingForZoom] = useState(false);
  const [meetingWarningInfo, setMeetingWarningInfo] = useState<any>(null);

  useEffect(() => {
    // Load AI generated content from localStorage
    const loadAiContent = () => {
      try {
        const storedContent = localStorage.getItem('demo_analysis');
        if (storedContent) {
          setAiContent(JSON.parse(storedContent));
        }
      } catch (error) {
        console.error('Failed to load AI content:', error);
      }
    };

    // Load demo state
    const loadDemoState = async () => {
      try {
        const stateInfo = await TauriService.getDemoState();
        setCurrentState(stateInfo.current_state);
      } catch (error) {
        console.error('Failed to load demo state:', error);
      }
    };

    // Listen for automatic meeting start event
    const setupEventListeners = async () => {
      try {
        // Listen for meeting auto-start event
        const unlistenMeetingStart = await listen('meeting-auto-start', (event) => {
          console.log('🔄 Meeting auto-started:', event.payload);
          setShowMeetingWarning(false);
          setIsWaitingForZoom(false);
          loadDemoState(); // Refresh state immediately
        });

        // Listen for meeting waiting event (Zoom is open but not focused)
        const unlistenMeetingWaiting = await listen('meeting-waiting', (event) => {
          console.log('⏰ Meeting waiting for Zoom focus:', event.payload);
          console.log('🔧 Setting isWaitingForZoom to true');
          setShowMeetingWarning(false);
          setIsWaitingForZoom(true);
          setMeetingWarningInfo(event.payload);
        });

        // Listen for meeting start warning event (meeting time but no Zoom)
        const unlistenMeetingWarning = await listen('meeting-start-warning', (event) => {
          console.log('⚠️ Meeting start warning:', event.payload);
          console.log('🔧 Setting showMeetingWarning to true');
          setShowMeetingWarning(true);
          setIsWaitingForZoom(false);
          setMeetingWarningInfo(event.payload);
        });

        // Listen for window focus changes (for debugging)
        const unlistenWindowFocus = await listen('window-focus-changed', (event) => {
          console.log('🪟 Window focus changed:', event.payload);
        });

        return () => {
          unlistenMeetingStart();
          unlistenMeetingWaiting();
          unlistenMeetingWarning();
          unlistenWindowFocus();
        };
      } catch (error) {
        console.error('Failed to setup event listeners:', error);
        return () => {};
      }
    };

    loadAiContent();
    loadDemoState();
    setIsLoading(false);

    // Setup event listeners
    let cleanupListeners: (() => void) | undefined;
    setupEventListeners().then(cleanup => {
      cleanupListeners = cleanup;
      console.log('✅ Event listeners setup complete');
    }).catch(error => {
      console.error('❌ Failed to setup event listeners:', error);
    });

    // Poll for state changes every 2 seconds (backup to events)
    const interval = setInterval(loadDemoState, 2000);
    
    return () => {
      clearInterval(interval);
      if (cleanupListeners) {
        cleanupListeners();
      }
    };
  }, []);

  const handleRestoreMainWindow = async () => {
    try {
      await TauriService.restoreMainWindow();
    } catch (error) {
      console.error('Error restoring main window:', error);
    }
  };

  const handleStartMeeting = async () => {
    try {
      await TauriService.startMeetingDemo();
      setCurrentState('InMeeting');
    } catch (error) {
      console.error('Error starting meeting:', error);
    }
  };

  const handleEndMeeting = async () => {
    try {
      await TauriService.endMeetingDemo();
      setCurrentState('PostMeetingWaitingUser');
    } catch (error) {
      console.error('Error ending meeting:', error);
    }
  };

  if (isLoading) {
    return (
      <div className="p-4 h-full bg-gray-50 flex items-center justify-center">
        <div>Loading demo...</div>
      </div>
    );
  }

  // Show post-meeting summary
  if (currentState === 'PostMeeting') {
    return <PostMeetingSummaryView />;
  }

  return (
    <div className="p-4 h-full bg-gray-50 overflow-y-auto">
      <div className="max-w-md mx-auto space-y-4">
        {/* Header */}
        <div className="bg-white rounded-lg p-4 shadow">
          <h1 className="text-xl font-bold mb-2 text-gray-900">Demo - {currentState}</h1>
          <div className="text-sm text-gray-600">
            Current state: <span className="font-semibold">{currentState}</span>
          </div>
          <div className="text-xs text-gray-500 mt-2">
            Debug: Warning={showMeetingWarning ? 'true' : 'false'}, Waiting={isWaitingForZoom ? 'true' : 'false'}, Info={meetingWarningInfo ? 'exists' : 'null'}
          </div>
        </div>

        {/* Meeting Start Warning Banner */}
        {showMeetingWarning && meetingWarningInfo && (
          <div className="bg-red-100 border-l-4 border-red-500 p-4 rounded-lg shadow">
            <div className="flex items-center">
              <div className="flex-shrink-0">
                <svg className="h-5 w-5 text-red-400" viewBox="0 0 20 20" fill="currentColor">
                  <path fillRule="evenodd" d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z" clipRule="evenodd" />
                </svg>
              </div>
              <div className="ml-3 flex-1">
                <h3 className="text-sm font-medium text-red-800">
                  ⚠️ Start Your Meeting!
                </h3>
                <p className="text-sm text-red-700 mt-1">
                  {meetingWarningInfo.message || 'Meeting time has arrived'} - Zoom is not running. Please start Zoom to begin your meeting.
                </p>
              </div>
            </div>
          </div>
        )}

        {/* Meeting Waiting Banner */}
        {isWaitingForZoom && meetingWarningInfo && (
          <div className="bg-yellow-100 border-l-4 border-yellow-500 p-4 rounded-lg shadow">
            <div className="flex items-center">
              <div className="flex-shrink-0">
                <svg className="h-5 w-5 text-yellow-400" viewBox="0 0 20 20" fill="currentColor">
                  <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm1-12a1 1 0 10-2 0v4a1 1 0 00.293.707l2.828 2.829a1 1 0 101.415-1.415L11 9.586V6z" clipRule="evenodd" />
                </svg>
              </div>
              <div className="ml-3 flex-1">
                <h3 className="text-sm font-medium text-yellow-800">
                  ⏰ Waiting for Zoom Meeting
                </h3>
                <p className="text-sm text-yellow-700 mt-1">
                  {meetingWarningInfo.message || 'Meeting time has arrived'} - Zoom is open but waiting for meeting to start. Click on your Zoom meeting to begin.
                </p>
              </div>
            </div>
          </div>
        )}

        {/* Demo Controls */}
        <div className="bg-white rounded-lg p-4 shadow">
          <h2 className="font-semibold mb-3 text-gray-900">Demo Controls</h2>
          <div className="space-y-2">
            {currentState === 'PreMeeting' && (
              <button 
                onClick={handleStartMeeting}
                className="w-full px-3 py-2 bg-green-500 text-white rounded hover:bg-green-600 transition-colors"
              >
                🚀 Start Meeting
              </button>
            )}
            
            {currentState === 'InMeeting' && (
              <button 
                onClick={handleEndMeeting}
                className="w-full px-3 py-2 bg-red-500 text-white rounded hover:bg-red-600 transition-colors"
              >
                ⏹️ End Meeting
              </button>
            )}
            
            <button 
              onClick={handleRestoreMainWindow}
              className="w-full px-3 py-2 bg-blue-500 text-white rounded hover:bg-blue-600 transition-colors"
            >
              🔙 Back to Configuration
            </button>
          </div>
        </div>

        {/* AI Generated Content Preview */}
        {aiContent && (
          <div className="space-y-3">
            {/* Prospect Information */}
            {aiContent.prospect_persona && (
              <div className="bg-white rounded-lg p-4 shadow">
                <h2 className="font-semibold mb-3 text-gray-900">👤 Prospect</h2>
                <div className="text-sm space-y-1">
                  <p><span className="font-medium">Name:</span> {aiContent.prospect_persona.contact_info?.name}</p>
                  <p><span className="font-medium">Title:</span> {aiContent.prospect_persona.contact_info?.title}</p>
                  <p><span className="font-medium">Company:</span> {aiContent.prospect_persona.company_info?.name}</p>
                  <p><span className="font-medium">Industry:</span> {aiContent.prospect_persona.company_info?.industry}</p>
                </div>
              </div>
            )}

            {/* Key Pain Points */}
            {aiContent.prospect_persona?.pain_points && (
              <div className="bg-white rounded-lg p-4 shadow">
                <h2 className="font-semibold mb-3 text-gray-900">🎯 Key Pain Points</h2>
                <div className="text-sm space-y-1">
                  {aiContent.prospect_persona.pain_points.slice(0, 3).map((point: string, index: number) => (
                    <p key={index} className="text-gray-700">• {point.split('(')[0].trim()}</p>
                  ))}
                </div>
              </div>
            )}

            {/* Success Stories */}
            {aiContent.success_stories?.success_stories && aiContent.success_stories.success_stories.length > 0 && (
              <div className="bg-white rounded-lg p-4 shadow">
                <h2 className="font-semibold mb-3 text-gray-900">📈 Success Stories</h2>
                <div className="text-sm space-y-2">
                  {aiContent.success_stories.success_stories.slice(0, 2).map((story: any, index: number) => (
                    <div key={index} className="border-l-2 border-blue-200 pl-3">
                      <p className="font-medium text-gray-900">{story.title}</p>
                      <p className="text-gray-600 text-xs">{story.company} - {story.industry}</p>
                    </div>
                  ))}
                </div>
              </div>
            )}

            {/* Quick Pricing */}
            {aiContent.pricing_info?.pricing_tiers && aiContent.pricing_info.pricing_tiers.length > 0 && (
              <div className="bg-white rounded-lg p-4 shadow">
                <h2 className="font-semibold mb-3 text-gray-900">💰 Pricing Options</h2>
                <div className="text-sm space-y-1">
                  {aiContent.pricing_info.pricing_tiers.slice(0, 2).map((tier: any, index: number) => (
                    <p key={index} className="text-gray-700">
                      <span className="font-medium">{tier.name}:</span> {tier.price}
                    </p>
                  ))}
                </div>
              </div>
            )}
          </div>
        )}

        {/* No AI Content Message */}
        {!aiContent && (
          <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
            <p className="text-sm text-yellow-800">
              ⚠️ No AI content available. Generate content in the configuration window first.
            </p>
          </div>
        )}
      </div>
    </div>
  );
};