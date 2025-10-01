// DemoConfigurationView.tsx - Demo setup component

import React, { useState, useEffect } from 'react';
import { TauriService } from '../services/tauriService';
import { DemoConfiguration } from '../types';

interface DemoConfigurationViewProps {
  onConfigurationComplete: () => void;
}

export const DemoConfigurationView: React.FC<DemoConfigurationViewProps> = ({ 
  onConfigurationComplete 
}) => {
    const [config, setConfig] = useState<DemoConfiguration>({
    speaker_a_name: '',
    speaker_b_name: '',
    website_url: '',
    our_company_domain: '',
    call_scenario: 'Discovery',
    known_information: [],
    meeting_start_minutes: 5,
    include_pre_meeting: true,
    include_in_meeting: true,
    include_post_meeting: true,
  });

  const [errors, setErrors] = useState<string[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isGeneratingContent, setIsGeneratingContent] = useState(false);
  const [generatedContent, setGeneratedContent] = useState<any>(null);
  const [contentError, setContentError] = useState<string | null>(null);
  const [useLastSettings, setUseLastSettings] = useState(false);
  const [lastSettingsAvailable, setLastSettingsAvailable] = useState(false);

  // Check if last settings are available on mount
  useEffect(() => {
    const checkLastSettings = async () => {
      try {
        const exists = await TauriService.checkDemoSettingsExists();
        setLastSettingsAvailable(exists);
      } catch (error) {
        console.log('Error checking for last settings:', error);
        setLastSettingsAvailable(false);
      }
    };

    checkLastSettings();
  }, []);

  // Load last settings when checkbox is checked
  useEffect(() => {
    if (useLastSettings && lastSettingsAvailable) {
      loadLastSettings();
    }
  }, [useLastSettings, lastSettingsAvailable]);

  const loadLastSettings = async () => {
    try {
      setIsLoading(true);
      const settingsData = await TauriService.loadDemoSettings();
      const settings = JSON.parse(settingsData);
      
      // Load demo configuration
      if (settings.demo_configuration) {
        setConfig(settings.demo_configuration);
        console.log('✅ Loaded demo configuration from last settings');
      }
      
      // Load AI content
      if (settings.ai_content) {
        setGeneratedContent(settings.ai_content);
        localStorage.setItem('demo_analysis', JSON.stringify(settings.ai_content));
        console.log('✅ Loaded AI content from last settings');
      }
      
    } catch (error) {
      console.error('Failed to load last settings:', error);
      setErrors(['Failed to load last settings: ' + error]);
      setUseLastSettings(false);
    } finally {
      setIsLoading(false);
    }
  };

  // Load existing configuration on mount (only if not using last settings)
  useEffect(() => {
    if (!useLastSettings) {
      const loadConfiguration = async () => {
        try {
          const existingConfig = await TauriService.getDemoConfiguration();
          if (existingConfig.speaker_a_name || existingConfig.speaker_b_name) {
            setConfig(existingConfig);
          }
        } catch (error) {
          console.log('No existing configuration found, using defaults');
        }
      };

      loadConfiguration();
    }
  }, [useLastSettings]);

  // Validate configuration in real-time
  const validateConfiguration = async (newConfig: DemoConfiguration): Promise<string[]> => {
    const validationErrors: string[] = [];

    try {
      await TauriService.validateDemoConfig(newConfig);
    } catch (error) {
      validationErrors.push(error as string);
    }

    return validationErrors;
  };

  // Handle form field changes
  const handleFieldChange = async (field: keyof DemoConfiguration, value: any) => {
    const newConfig = { ...config, [field]: value };

    // Handle checkbox dependencies
    if (field === 'include_in_meeting' && value === true) {
      newConfig.include_pre_meeting = true;
    }

    if (field === 'include_post_meeting' && value === true) {
      newConfig.include_pre_meeting = true;
      newConfig.include_in_meeting = true;
    }

    if (field === 'include_pre_meeting' && value === false) {
      newConfig.include_in_meeting = false;
      newConfig.include_post_meeting = false;
    }

    if (field === 'include_in_meeting' && value === false) {
      newConfig.include_post_meeting = false;
    }

    setConfig(newConfig);

    // Validate in real-time
    const validationErrors = await validateConfiguration(newConfig);
    setErrors(validationErrors);
  };

  // Handle form submission
  const handleStartDemo = async () => {
    setIsLoading(true);
    setErrors([]);

    try {
      // Final validation
      const validationErrors = await validateConfiguration(config);
      if (validationErrors.length > 0) {
        setErrors(validationErrors);
        setIsLoading(false);
        return;
      }

      // Save configuration
      await TauriService.configureDemoNow(config);
      
      console.log('✅ Demo configuration saved successfully');
      
      // Use pre-generated content if available, otherwise run AI analysis
      if (generatedContent) {
        console.log('📋 Using pre-generated AI content');
        localStorage.setItem('demo_analysis', JSON.stringify(generatedContent));
      } else {
        // Run AI analysis in background
        console.log('🤖 Starting AI analysis...');
        try {
          const analysisResult = await TauriService.runCompleteAnalysis(config);
          console.log('✅ AI analysis completed:', analysisResult);
          
          // Store analysis results for demo use
          localStorage.setItem('demo_analysis', JSON.stringify(analysisResult));
        } catch (aiError) {
          console.warn('⚠️ AI analysis failed, continuing with demo:', aiError);
          // Continue with demo even if AI analysis fails
        }
      }
      
      // Save current settings for "Use Last Settings" feature
      try {
        const aiContentString = generatedContent ? JSON.stringify(generatedContent) : undefined;
        await TauriService.saveDemoSettings(aiContentString);
        console.log('✅ Demo settings saved successfully');
      } catch (saveError) {
        console.warn('⚠️ Failed to save demo settings:', saveError);
        // Continue with demo even if save fails
      }

      // Start demo
      await TauriService.startDemo();
      
      console.log('✅ Demo started successfully');
      onConfigurationComplete();
      
    } catch (error) {
      setErrors([error as string]);
    } finally {
      setIsLoading(false);
    }
  };

  // Handle AI content generation
  const handleGenerateContent = async () => {
    setIsGeneratingContent(true);
    setContentError(null);
    setGeneratedContent(null);

    try {
      // Validate configuration before generating content
      const validationErrors = await validateConfiguration(config);
      if (validationErrors.length > 0) {
        setContentError('Please fix configuration errors before generating content');
        return;
      }

      console.log('🤖 Starting AI content generation...');
      
      // Run complete AI analysis
      const analysisResult = await TauriService.runCompleteAnalysis(config);
      
      console.log('✅ AI content generation completed:', analysisResult);
      setGeneratedContent(analysisResult);
      
    } catch (error) {
      console.error('❌ Content generation failed:', error);
      setContentError(`Content generation failed: ${error}`);
    } finally {
      setIsGeneratingContent(false);
    }
  };

  const isFormValid = config.speaker_a_name.trim() !== '' && 
                     config.speaker_b_name.trim() !== '' && 
                     config.meeting_start_minutes > 0 &&
                     errors.length === 0;

  return (
    <div style={{ 
      padding: '20px', 
      maxWidth: '500px', 
      margin: '0 auto',
      fontFamily: 'system-ui, -apple-system, sans-serif'
    }}>
      <h1>Demo Configuration</h1>
      <p>Configure your Relaivant meeting awareness demo</p>

      {/* Use Last Settings Checkbox */}
      {lastSettingsAvailable && (
        <div style={{ 
          marginBottom: '20px', 
          padding: '15px',
          backgroundColor: '#f8f9fa',
          border: '1px solid #e9ecef',
          borderRadius: '6px'
        }}>
          <label style={{ 
            display: 'flex', 
            alignItems: 'center', 
            cursor: 'pointer',
            fontSize: '14px',
            fontWeight: '500'
          }}>
            <input
              type="checkbox"
              checked={useLastSettings}
              onChange={(e) => setUseLastSettings(e.target.checked)}
              style={{ 
                marginRight: '8px',
                transform: 'scale(1.1)'
              }}
            />
            Use Last Settings
            <span style={{ 
              marginLeft: '8px', 
              color: '#6c757d',
              fontSize: '12px',
              fontWeight: 'normal'
            }}>
              (Load previous configuration and AI content)
            </span>
          </label>
        </div>
      )}

      {/* Speaker Names */}
      <div style={{ marginBottom: '20px' }}>
        <h3>Speaker Information</h3>
        
        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Speaker A Name (You):
          </label>
          <input
            type="text"
            value={config.speaker_a_name}
            onChange={(e) => handleFieldChange('speaker_a_name', e.target.value)}
            placeholder="Enter your name"
            style={{
              width: '100%',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px'
            }}
          />
        </div>

        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Speaker B Name (Customer):
          </label>
          <input
            type="text"
            value={config.speaker_b_name}
            onChange={(e) => handleFieldChange('speaker_b_name', e.target.value)}
            placeholder="Enter customer name"
            style={{
              width: '100%',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px'
            }}
          />
        </div>

        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Customer Website URL:
          </label>
          <input
            type="url"
            value={config.website_url}
            onChange={(e) => handleFieldChange('website_url', e.target.value)}
            placeholder="https://example.com"
            style={{
              width: '100%',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px'
            }}
          />
        </div>

        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Our Company Domain:
          </label>
          <input
            type="url"
            value={config.our_company_domain}
            onChange={(e) => handleFieldChange('our_company_domain', e.target.value)}
            placeholder="https://ourcompany.com"
            style={{
              width: '100%',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px'
            }}
          />
        </div>
      </div>

      {/* Call Scenario */}
      <div style={{ marginBottom: '20px' }}>
        <h3>Call Scenario</h3>
        
        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Scenario Type:
          </label>
          <select
            value={config.call_scenario}
            onChange={(e) => handleFieldChange('call_scenario', e.target.value)}
            style={{
              width: '100%',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px',
              backgroundColor: 'white'
            }}
          >
            <option value="Discovery">Discovery</option>
            <option value="Cold Call" disabled>Cold Call (Coming Soon)</option>
            <option value="Qualification" disabled>Qualification (Post-Discovery) (Coming Soon)</option>
            <option value="Proposal" disabled>Proposal (Coming Soon)</option>
            <option value="Demonstration" disabled>Demonstration (Coming Soon)</option>
            <option value="Negotiation" disabled>Negotiation (Coming Soon)</option>
            <option value="Planning" disabled>Planning (Coming Soon)</option>
            <option value="Follow-up" disabled>Follow-up (Coming Soon)</option>
            <option value="Contracting" disabled>Contracting (Coming Soon)</option>
            <option value="Legal" disabled>Legal (Coming Soon)</option>
          </select>
        </div>

        {/* Known Information - Show only for Discovery and Cold Call */}
        {(config.call_scenario === 'Discovery' || config.call_scenario === 'Cold Call') && (
          <div style={{ marginBottom: '10px' }}>
            <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
              Known Information (Select all that apply):
            </label>
            <div style={{ 
              border: '1px solid #ccc', 
              borderRadius: '4px', 
              padding: '10px',
              backgroundColor: '#f9f9f9'
            }}>
              {[
                'Job Title',
                'Management Role',
                'Headcount Size', 
                'Budgetary Decision Making',
                'Technology Capacity'
              ].map((item) => (
                <div key={item} style={{ marginBottom: '5px' }}>
                  <label style={{ display: 'flex', alignItems: 'center', cursor: 'pointer' }}>
                    <input
                      type="checkbox"
                      checked={config.known_information.includes(item)}
                      onChange={(e) => {
                        const newKnownInfo = e.target.checked
                          ? [...config.known_information, item]
                          : config.known_information.filter(info => info !== item);
                        handleFieldChange('known_information', newKnownInfo);
                      }}
                      style={{ marginRight: '8px' }}
                    />
                    {item}
                  </label>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* Meeting Timing */}
      <div style={{ marginBottom: '20px' }}>
        <h3>Meeting Timing</h3>
        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'block', marginBottom: '5px', fontWeight: 'bold' }}>
            Meeting starts in (minutes):
          </label>
          <input
            type="number"
            min="1"
            max="60"
            value={config.meeting_start_minutes}
            onChange={(e) => handleFieldChange('meeting_start_minutes', parseInt(e.target.value) || 1)}
            style={{
              width: '100px',
              padding: '8px',
              border: '1px solid #ccc',
              borderRadius: '4px',
              fontSize: '14px'
            }}
          />
          <span style={{ marginLeft: '10px', color: '#666' }}>
            Meeting will start at: {new Date(Date.now() + config.meeting_start_minutes * 60000).toLocaleTimeString()}
          </span>
        </div>
      </div>

      {/* Demo Steps */}
      <div style={{ marginBottom: '20px' }}>
        <h3>Demo Steps to Include</h3>
        
        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'flex', alignItems: 'center', cursor: 'pointer' }}>
            <input
              type="checkbox"
              checked={config.include_pre_meeting}
              onChange={(e) => handleFieldChange('include_pre_meeting', e.target.checked)}
              style={{ marginRight: '8px' }}
            />
            <strong>Pre-Meeting Preparation</strong>
          </label>
          <p style={{ margin: '5px 0 0 24px', color: '#666', fontSize: '14px' }}>
            Show customer context and meeting prep view
          </p>
        </div>

        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'flex', alignItems: 'center', cursor: 'pointer' }}>
            <input
              type="checkbox"
              checked={config.include_in_meeting}
              onChange={(e) => handleFieldChange('include_in_meeting', e.target.checked)}
              style={{ marginRight: '8px' }}
            />
            <strong>In-Meeting Experience</strong>
          </label>
          <p style={{ margin: '5px 0 0 24px', color: '#666', fontSize: '14px' }}>
            Real-time transcription, AI recommendations, overlay mode
          </p>
          {config.include_in_meeting && !config.include_pre_meeting && (
            <p style={{ margin: '5px 0 0 24px', color: '#e74c3c', fontSize: '12px' }}>
              ⚠️ Pre-Meeting step will be auto-enabled
            </p>
          )}
        </div>

        <div style={{ marginBottom: '10px' }}>
          <label style={{ display: 'flex', alignItems: 'center', cursor: 'pointer' }}>
            <input
              type="checkbox"
              checked={config.include_post_meeting}
              onChange={(e) => handleFieldChange('include_post_meeting', e.target.checked)}
              style={{ marginRight: '8px' }}
            />
            <strong>Post-Meeting Review</strong>
          </label>
          <p style={{ margin: '5px 0 0 24px', color: '#666', fontSize: '14px' }}>
            Meeting summary, full-screen analysis view
          </p>
          {config.include_post_meeting && (!config.include_pre_meeting || !config.include_in_meeting) && (
            <p style={{ margin: '5px 0 0 24px', color: '#e74c3c', fontSize: '12px' }}>
              ⚠️ All previous steps will be auto-enabled
            </p>
          )}
        </div>
      </div>

      {/* Error Display */}
      {errors.length > 0 && (
        <div style={{
          backgroundColor: '#fee',
          border: '1px solid #fcc',
          borderRadius: '4px',
          padding: '10px',
          marginBottom: '20px'
        }}>
          <h4 style={{ margin: '0 0 10px 0', color: '#c33' }}>Configuration Errors:</h4>
          <ul style={{ margin: 0, paddingLeft: '20px' }}>
            {errors.map((error, index) => (
              <li key={index} style={{ color: '#c33' }}>{error}</li>
            ))}
          </ul>
        </div>
      )}

      {/* Generate Content Button */}
      <button
        onClick={handleGenerateContent}
        disabled={!isFormValid || isGeneratingContent || isLoading}
        style={{
          width: '100%',
          padding: '12px',
          backgroundColor: isFormValid && !isGeneratingContent && !isLoading ? '#28a745' : '#ccc',
          color: 'white',
          border: 'none',
          borderRadius: '4px',
          fontSize: '16px',
          fontWeight: 'bold',
          cursor: isFormValid && !isGeneratingContent && !isLoading ? 'pointer' : 'not-allowed',
          marginBottom: '10px'
        }}
      >
        {isGeneratingContent ? '🤖 Generating AI Content...' : '🔮 Generate Content Preview'}
      </button>

      {/* Content Error Display */}
      {contentError && (
        <div style={{
          marginBottom: '10px',
          padding: '10px',
          backgroundColor: '#f8d7da',
          color: '#721c24',
          border: '1px solid #f5c6cb',
          borderRadius: '4px',
          fontSize: '14px'
        }}>
          {contentError}
        </div>
      )}

      {/* Generated Content Display */}
      {generatedContent && (
        <div style={{
          marginBottom: '20px',
          padding: '15px',
          backgroundColor: '#d4edda',
          color: '#155724',
          border: '1px solid #c3e6cb',
          borderRadius: '4px'
        }}>
          <h4 style={{ margin: '0 0 15px 0', color: '#155724' }}>🤖 AI Generated Content Preview:</h4>
          
          {/* Prospect Persona */}
          {generatedContent.prospect_persona && (
            <div style={{ marginBottom: '15px' }}>
              <h5 style={{ margin: '0 0 8px 0' }}>👤 Prospect Persona:</h5>
              <div style={{ paddingLeft: '10px', fontSize: '14px' }}>
                <p><strong>Name:</strong> {generatedContent.prospect_persona.contact_info?.name}</p>
                <p><strong>Title:</strong> {generatedContent.prospect_persona.contact_info?.title}</p>
                <p><strong>Company:</strong> {generatedContent.prospect_persona.company_info?.name}</p>
                <p><strong>Industry:</strong> {generatedContent.prospect_persona.company_info?.industry}</p>
                <p><strong>Pain Points:</strong> {generatedContent.prospect_persona.pain_points?.join(', ')}</p>
              </div>
            </div>
          )}

          {/* Company Analysis */}
          {generatedContent.company_analysis && (
            <div style={{ marginBottom: '15px' }}>
              <h5 style={{ margin: '0 0 8px 0' }}>🏢 Our Company Analysis:</h5>
              <div style={{ paddingLeft: '10px', fontSize: '14px' }}>
                <p><strong>Company:</strong> {generatedContent.company_analysis.name}</p>
                <p><strong>Products:</strong> {generatedContent.company_analysis.products?.join(', ')}</p>
                <p><strong>Services:</strong> {generatedContent.company_analysis.services?.join(', ')}</p>
                <p><strong>Recent News:</strong> {generatedContent.company_analysis.recent_news?.join(', ')}</p>
                <p><strong>Company Updates:</strong> {generatedContent.company_analysis.company_updates?.join(', ')}</p>
              </div>
            </div>
          )}

          {/* Success Stories */}
          {generatedContent.success_stories && generatedContent.success_stories.success_stories && generatedContent.success_stories.success_stories.length > 0 && (
            <div style={{ marginBottom: '15px' }}>
              <h5 style={{ margin: '0 0 8px 0' }}>📈 Relevant Success Stories:</h5>
              <div style={{ paddingLeft: '10px', fontSize: '14px' }}>
                {generatedContent.success_stories.success_stories.map((story: any, index: number) => (
                  <div key={index} style={{ marginBottom: '12px', padding: '8px', backgroundColor: '#f8f9fa', borderRadius: '4px' }}>
                    <p style={{ margin: '0 0 4px 0' }}><strong>{story.title}</strong></p>
                    <p style={{ margin: '0 0 4px 0', fontSize: '13px' }}><em>{story.company} - {story.industry}</em></p>
                    <p style={{ margin: '0 0 4px 0', fontSize: '13px' }}><strong>Challenge:</strong> {story.challenge}</p>
                    <p style={{ margin: '0 0 4px 0', fontSize: '13px' }}><strong>Solution:</strong> {story.solution}</p>
                    <p style={{ margin: '0 0 4px 0', fontSize: '13px' }}><strong>Results:</strong> {story.results}</p>
                    <p style={{ margin: '0', fontSize: '12px', fontStyle: 'italic' }}><strong>Relevance:</strong> {story.relevance_to_prospect}</p>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* Pricing Information */}
          {generatedContent.pricing_info && (
            <div style={{ marginBottom: '15px' }}>
              <h5 style={{ margin: '0 0 8px 0' }}>💰 Pricing Information:</h5>
              <div style={{ paddingLeft: '10px', fontSize: '14px' }}>
                {/* Pricing Tiers */}
                {generatedContent.pricing_info.pricing_tiers && generatedContent.pricing_info.pricing_tiers.length > 0 && (
                  <div style={{ marginBottom: '10px' }}>
                    <p style={{ margin: '0 0 6px 0' }}><strong>Pricing Tiers:</strong></p>
                    {generatedContent.pricing_info.pricing_tiers.map((tier: any, index: number) => (
                      <div key={index} style={{ marginLeft: '10px', marginBottom: '8px', padding: '6px', backgroundColor: '#f8f9fa', borderRadius: '3px' }}>
                        <p style={{ margin: '0 0 3px 0' }}><strong>{tier.name}:</strong> {tier.price}</p>
                        <p style={{ margin: '0 0 3px 0', fontSize: '13px' }}><em>Best for:</em> {tier.best_for}</p>
                        <p style={{ margin: '0', fontSize: '13px' }}><em>Features:</em> {tier.features?.join(', ')}</p>
                      </div>
                    ))}
                  </div>
                )}
                
                {/* Infographic Data */}
                {generatedContent.pricing_info.infographic_data && (
                  <div style={{ marginBottom: '10px' }}>
                    <p style={{ margin: '0 0 6px 0' }}><strong>ROI & Performance Metrics:</strong></p>
                    <div style={{ marginLeft: '10px', fontSize: '13px' }}>
                      {generatedContent.pricing_info.infographic_data.roi_metrics && (
                        <p style={{ margin: '0 0 4px 0' }}><em>ROI:</em> {generatedContent.pricing_info.infographic_data.roi_metrics.join(', ')}</p>
                      )}
                      {generatedContent.pricing_info.infographic_data.cost_savings && (
                        <p style={{ margin: '0 0 4px 0' }}><em>Cost Savings:</em> {generatedContent.pricing_info.infographic_data.cost_savings.join(', ')}</p>
                      )}
                      {generatedContent.pricing_info.infographic_data.performance_improvements && (
                        <p style={{ margin: '0' }}><em>Performance:</em> {generatedContent.pricing_info.infographic_data.performance_improvements.join(', ')}</p>
                      )}
                    </div>
                  </div>
                )}
                
                {/* Relevant Links */}
                {generatedContent.pricing_info.relevant_links && generatedContent.pricing_info.relevant_links.length > 0 && (
                  <div>
                    <p style={{ margin: '0 0 6px 0' }}><strong>Relevant Links:</strong></p>
                    <div style={{ marginLeft: '10px', fontSize: '13px' }}>
                      {generatedContent.pricing_info.relevant_links.map((link: any, index: number) => (
                        <p key={index} style={{ margin: '0 0 4px 0' }}>
                          <a href={link.url} target="_blank" rel="noopener noreferrer" style={{ color: '#0066cc' }}>
                            {link.title}
                          </a> - {link.description}
                        </p>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
          )}

          <p style={{ margin: '0', fontStyle: 'italic', fontSize: '12px' }}>
            ✅ Content generated successfully! This information will be used during the demo.
          </p>
        </div>
      )}

      {/* Start Demo Button */}
      <button
        onClick={handleStartDemo}
        disabled={!isFormValid || isLoading}
        style={{
          width: '100%',
          padding: '12px',
          backgroundColor: isFormValid && !isLoading ? '#007bff' : '#ccc',
          color: 'white',
          border: 'none',
          borderRadius: '4px',
          fontSize: '16px',
          fontWeight: 'bold',
          cursor: isFormValid && !isLoading ? 'pointer' : 'not-allowed'
        }}
      >
        {isLoading ? 
          (generatedContent ? '🚀 Starting Demo with Generated Content...' : '🤖 Configuring Demo & Running AI Analysis...') : 
          (generatedContent ? '🚀 Start Demo (Content Ready)' : 'Start Demo')
        }
      </button>

      {/* Configuration Summary */}
      {isFormValid && (
        <div style={{
          marginTop: '20px',
          padding: '15px',
          backgroundColor: '#f8f9fa',
          border: '1px solid #dee2e6',
          borderRadius: '4px'
        }}>
          <h4 style={{ margin: '0 0 10px 0' }}>Demo Summary:</h4>
          <ul style={{ margin: 0, paddingLeft: '20px' }}>
            <li><strong>Speakers:</strong> {config.speaker_a_name} & {config.speaker_b_name}</li>
            <li><strong>Customer URL:</strong> {config.website_url}</li>
            <li><strong>Our Company:</strong> {config.our_company_domain}</li>
            <li><strong>Scenario:</strong> {config.call_scenario}</li>
            {config.known_information.length > 0 && (
              <li><strong>Known Info:</strong> {config.known_information.join(', ')}</li>
            )}
            <li><strong>Meeting starts:</strong> {config.meeting_start_minutes} minute(s) from now</li>
            <li><strong>Steps included:</strong> {
              [
                config.include_pre_meeting && 'Pre-Meeting',
                config.include_in_meeting && 'In-Meeting', 
                config.include_post_meeting && 'Post-Meeting'
              ].filter(Boolean).join(', ')
            }</li>
            <li><strong>AI Analysis:</strong> Will analyze both websites and generate persona & materials</li>
          </ul>
        </div>
      )}
    </div>
  );
};