// PlaceholderView.tsx - Placeholder for in-meeting tool views

import React from 'react';

interface PlaceholderViewProps {
  title: string;
  description: string;
  icon: string;
}

export const PlaceholderView: React.FC<PlaceholderViewProps> = ({ title, description, icon }) => {
  return (
    <div style={{ 
      minHeight: '100vh', 
      background: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)', 
      padding: '16px',
      fontFamily: 'system-ui, -apple-system, sans-serif'
    }}>
      <div style={{ maxWidth: '600px', margin: '0 auto' }}>
        <div style={{ 
          background: 'white', 
          borderRadius: '8px', 
          boxShadow: '0 4px 6px rgba(0, 0, 0, 0.1)', 
          padding: '40px', 
          textAlign: 'center'
        }}>
          <div style={{ fontSize: '48px', marginBottom: '16px' }}>{icon}</div>
          <h1 style={{ margin: '0 0 16px 0', fontSize: '24px', fontWeight: 'bold', color: '#1f2937' }}>
            {title}
          </h1>
          <p style={{ margin: 0, color: '#6b7280', fontSize: '16px', lineHeight: '1.5' }}>
            {description}
          </p>
          
          <div style={{ 
            marginTop: '32px',
            padding: '16px',
            backgroundColor: '#f8fafc',
            borderRadius: '6px',
            color: '#4b5563'
          }}>
            This feature is coming soon! Currently, only the transcript view is fully implemented 
            with real-time audio capture and transcription.
          </div>
        </div>
      </div>
    </div>
  );
};