import React, { useState, useRef } from 'react';

const AudioRecordingView: React.FC = () => {
  const [isRecording, setIsRecording] = useState(false);
  const [recordingStatus, setRecordingStatus] = useState<string>('Ready to record');
  const [recordingDuration, setRecordingDuration] = useState(0);
  const [audioBlob, setAudioBlob] = useState<Blob | null>(null);
  const [audioUrl, setAudioUrl] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const audioChunksRef = useRef<Blob[]>([]);
  const intervalRef = useRef<number | null>(null);

  const startRecording = async () => {
    try {
      setLoading(true);
      setRecordingStatus('Requesting microphone access...');
      
      // Request microphone access
      const stream = await navigator.mediaDevices.getUserMedia({ 
        audio: {
          echoCancellation: true,
          noiseSuppression: true,
          autoGainControl: true,
        } 
      });

      // Create MediaRecorder
      const mediaRecorder = new MediaRecorder(stream, {
        mimeType: MediaRecorder.isTypeSupported('audio/webm') ? 'audio/webm' : 'audio/mp4'
      });
      
      mediaRecorderRef.current = mediaRecorder;
      audioChunksRef.current = [];

      // Handle data available
      mediaRecorder.ondataavailable = (event) => {
        if (event.data.size > 0) {
          audioChunksRef.current.push(event.data);
        }
      };

      // Handle recording stop
      mediaRecorder.onstop = () => {
        const audioBlob = new Blob(audioChunksRef.current, { 
          type: mediaRecorder.mimeType 
        });
        setAudioBlob(audioBlob);
        
        // Create audio URL for playback
        const url = URL.createObjectURL(audioBlob);
        setAudioUrl(url);
        
        setRecordingStatus(`Recording completed - ${formatDuration(recordingDuration)}`);
        
        // Stop all tracks
        stream.getTracks().forEach(track => track.stop());
      };

      // Start recording
      mediaRecorder.start(100); // Collect data every 100ms
      setIsRecording(true);
      setRecordingDuration(0);
      setRecordingStatus('Recording...');
      
      // Start duration timer
      intervalRef.current = setInterval(() => {
        setRecordingDuration(prev => prev + 1);
      }, 1000);

    } catch (error) {
      console.error('Error starting recording:', error);
      setRecordingStatus(`Recording failed: ${error}`);
    }
    setLoading(false);
  };

  const stopRecording = () => {
    if (mediaRecorderRef.current && isRecording) {
      mediaRecorderRef.current.stop();
      setIsRecording(false);
      
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
        intervalRef.current = null;
      }
      
      setRecordingStatus('Stopping recording...');
    }
  };

  const clearRecording = () => {
    setAudioBlob(null);
    if (audioUrl) {
      URL.revokeObjectURL(audioUrl);
      setAudioUrl(null);
    }
    setRecordingDuration(0);
    setRecordingStatus('Ready to record');
  };

  const formatDuration = (seconds: number): string => {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${mins}:${secs.toString().padStart(2, '0')}`;
  };

  const getStatusColor = (status: string): string => {
    if (status.includes('Recording')) return 'text-blue-600';
    if (status.includes('completed')) return 'text-green-600';
    if (status.includes('failed') || status.includes('Error')) return 'text-red-600';
    return 'text-gray-600';
  };

  return (
    <div className="p-6 max-w-2xl mx-auto">
      <div className="bg-white rounded-lg shadow-lg p-6">
        <h1 className="text-2xl font-bold mb-6 text-center">Cpal Rust</h1>
        
        {/* Recording Controls */}
        <div className="mb-6 p-4 bg-gray-50 rounded-lg">
          <h2 className="text-lg font-semibold mb-4">Recording Controls</h2>
          
          <div className="mb-4">
            <p className={`font-medium ${getStatusColor(recordingStatus)}`}>
              Status: {recordingStatus}
            </p>
            {isRecording && (
              <p className="text-blue-600 font-mono text-lg">
                Duration: {formatDuration(recordingDuration)}
              </p>
            )}
          </div>

          <div className="flex gap-4">
            <button
              onClick={startRecording}
              disabled={isRecording || loading}
              className={`px-6 py-3 rounded font-medium ${
                isRecording || loading
                  ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                  : 'bg-red-500 text-white hover:bg-red-600'
              }`}
            >
              {loading ? 'Starting...' : '🎤 Start Recording'}
            </button>

            <button
              onClick={stopRecording}
              disabled={!isRecording}
              className={`px-6 py-3 rounded font-medium ${
                !isRecording
                  ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                  : 'bg-blue-500 text-white hover:bg-blue-600'
              }`}
            >
              ⏹️ Stop Recording
            </button>

            <button
              onClick={clearRecording}
              disabled={!audioBlob || isRecording}
              className={`px-6 py-3 rounded font-medium ${
                !audioBlob || isRecording
                  ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                  : 'bg-gray-500 text-white hover:bg-gray-600'
              }`}
            >
              🗑️ Clear
            </button>
          </div>
        </div>

        {/* Audio Playback */}
        {audioUrl && (
          <div className="mb-6 p-4 bg-green-50 rounded-lg">
            <h2 className="text-lg font-semibold mb-3 text-green-800">Recorded Audio</h2>
            <audio 
              controls 
              className="w-full mb-3"
              src={audioUrl}
            >
              Your browser does not support the audio element.
            </audio>
            <div className="text-sm text-green-700">
              <p>Recording Duration: {formatDuration(recordingDuration)}</p>
              <p>File Size: {audioBlob ? (audioBlob.size / 1024).toFixed(1) + ' KB' : 'Unknown'}</p>
              <p>Format: {mediaRecorderRef.current?.mimeType || 'Unknown'}</p>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

export default AudioRecordingView;