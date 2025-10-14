import React, { useState } from 'react';
import { TauriService } from '../services/tauriService';

interface RunningApp {
  pid: number;
  name: string;
  bundle_id: string;
  audio_active: boolean;
  object_id: number;
}

const AudioTestView: React.FC = () => {
  const [responses, setResponses] = useState<{ [key: string]: string }>({});
  const [loading, setLoading] = useState<{ [key: string]: boolean }>({});
  const [apps, setApps] = useState<RunningApp[]>([]);
  const [selectedApp, setSelectedApp] = useState<RunningApp | null>(null);

  const handleApiCall = async (apiName: string, apiFunction: () => Promise<any>) => {
    setLoading(prev => ({ ...prev, [apiName]: true }));
    try {
      const result = await apiFunction();
      const responseText = typeof result === 'string' ? result : JSON.stringify(result, null, 2);
      setResponses(prev => ({ ...prev, [apiName]: responseText }));
      
      // If this was a getCapturableApps call, update the apps list
      if (apiName === 'getCapturableApps' && Array.isArray(result)) {
        setApps(result);
      }
    } catch (error) {
      setResponses(prev => ({ ...prev, [apiName]: `Error: ${error}` }));
    }
    setLoading(prev => ({ ...prev, [apiName]: false }));
  };

  const handleTestAudioCapture = async () => {
    if (!selectedApp) {
      setResponses(prev => ({ ...prev, testAudioCapture: 'Error: No app selected. Please select an app first.' }));
      return;
    }
    
    await handleApiCall('testAudioCapture', () => TauriService.testAudioCapture(selectedApp));
  };

  const clearResponse = (apiName: string) => {
    setResponses(prev => ({ ...prev, [apiName]: '' }));
  };

  const apiButtons = [
    {
      name: 'requestAudioPermission',
      label: 'Request Audio Permission',
      function: () => TauriService.requestAudioPermission()
    },
    {
      name: 'requestMicrophonePermission',
      label: 'Request Microphone Permission',
      function: () => TauriService.requestMicrophonePermission()
    },
    {
      name: 'getCapturableApps',
      label: 'Get Capturable Apps',
      function: () => TauriService.getCapturableApps()
    }
  ];

  return (
    <div className="p-6 max-w-6xl mx-auto">
      <h1 className="text-3xl font-bold text-gray-900 mb-8">Saqib</h1>
      
      {/* App Selection Section */}
      <div className="mb-8 bg-white rounded-lg shadow-md p-6">
        <h2 className="text-xl font-semibold text-gray-800 mb-4">App Selection</h2>
        
        {apps.length > 0 ? (
          <div>
            <p className="text-sm text-gray-600 mb-3">Select an app to test audio capture:</p>
            <div className="space-y-2 max-h-64 overflow-y-auto">
              {apps.map((app) => (
                <div
                  key={app.pid}
                  className={`p-3 border rounded-md cursor-pointer transition-colors ${
                    selectedApp?.pid === app.pid
                      ? 'border-blue-500 bg-blue-50'
                      : 'border-gray-200 hover:border-gray-300 hover:bg-gray-50'
                  }`}
                  onClick={() => setSelectedApp(app)}
                >
                  <div className="flex items-center justify-between">
                    <div>
                      <p className="font-medium text-gray-900">{app.name}</p>
                      <p className="text-sm text-gray-600">PID: {app.pid}</p>
                    </div>
                    <div className="text-xs text-gray-500">
                      {app.bundle_id || 'No bundle ID'}
                    </div>
                    {app.audio_active && (
                      <div className="text-xs text-green-600 font-medium">
                        🎵 Audio Active
                      </div>
                    )}
                  </div>
                </div>
              ))}
            </div>
            
            {selectedApp && (
              <div className="mt-4 p-3 bg-blue-50 border border-blue-200 rounded-md">
                <p className="text-sm text-blue-800">
                  Selected: <strong>{selectedApp.name}</strong> (PID: {selectedApp.pid})
                </p>
              </div>
            )}
          </div>
        ) : (
          <p className="text-gray-500 italic">No apps loaded. Click "Get Capturable Apps" to load applications.</p>
        )}
      </div>

      {/* Test Audio Capture Button */}
      <div className="mb-8 bg-white rounded-lg shadow-md p-6">
        <h2 className="text-xl font-semibold text-gray-800 mb-4">Test Audio Capture</h2>
        <div className="flex items-center gap-3 mb-3">
          <button
            onClick={handleTestAudioCapture}
            disabled={loading.testAudioCapture || !selectedApp}
            className={`px-6 py-3 rounded font-medium ${
              loading.testAudioCapture || !selectedApp
                ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                : 'bg-red-600 text-white hover:bg-red-700'
            }`}
          >
            {loading.testAudioCapture ? 'Testing...' : 'Test Audio Capture'}
          </button>
          
          {responses.testAudioCapture && (
            <button
              onClick={() => clearResponse('testAudioCapture')}
              className="px-3 py-1 bg-gray-500 text-white text-sm rounded hover:bg-gray-600"
            >
              Clear
            </button>
          )}
        </div>
        
        {!selectedApp && (
          <p className="text-sm text-gray-600 italic mb-3">
            Please select an app above to enable audio capture testing.
          </p>
        )}
        
        {responses.testAudioCapture && (
          <div className="bg-gray-50 rounded border p-3">
            <h4 className="text-sm font-semibold text-gray-700 mb-2">Response:</h4>
            <pre className="text-xs text-gray-800 whitespace-pre-wrap break-all max-h-64 overflow-y-auto">
              {responses.testAudioCapture}
            </pre>
          </div>
        )}
      </div>

      {/* API Buttons Grid */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {apiButtons.map((api) => (
          <div key={api.name} className="bg-white rounded-lg shadow-md p-4">
            <div className="flex items-center gap-3 mb-3">
              <button
                onClick={() => handleApiCall(api.name, api.function)}
                disabled={loading[api.name]}
                className="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed flex-shrink-0"
              >
                {loading[api.name] ? 'Loading...' : api.label}
              </button>
              
              {responses[api.name] && (
                <button
                  onClick={() => clearResponse(api.name)}
                  className="px-3 py-1 bg-gray-500 text-white text-sm rounded hover:bg-gray-600"
                >
                  Clear
                </button>
              )}
            </div>
            
            {responses[api.name] && (
              <div className="bg-gray-50 rounded border p-3">
                <h4 className="text-sm font-semibold text-gray-700 mb-2">Response:</h4>
                <pre className="text-xs text-gray-800 whitespace-pre-wrap break-all max-h-64 overflow-y-auto">
                  {responses[api.name]}
                </pre>
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  );
};

export default AudioTestView;