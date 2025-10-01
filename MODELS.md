# Model Setup Instructions

This project requires Whisper model files that are not included in the repository due to their large size.

## Required Models

### 1. Whisper Transcription Model
- **File:** `ggml-small-q5_1.bin` (189.49 MB)
- **Location:** Place in `/models/` directory
- **Download:** https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-small-q5_1.bin

### 2. Silero Voice Activity Detection (Optional)
- **File:** `ggml-silero-v5.1.2.bin`
- **Location:** Place in `/models/` directory  
- **Download:** https://github.com/ggerganov/whisper.cpp/raw/master/models/ggml-silero-v5.1.2.bin

## Quick Setup

```bash
# Create models directory
mkdir -p models

# Download Whisper model (required)
curl -L -o models/ggml-small-q5_1.bin https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin

# Download Silero VAD model (optional)
curl -L -o models/ggml-silero-v5.1.2.bin https://github.com/ggerganov/whisper.cpp/raw/master/models/ggml-silero-v5.1.2.bin
```

## Verification

After downloading, verify the files exist:
```bash
ls -la models/
# Should show:
# ggml-small-q5_1.bin (189.49 MB)
# ggml-silero-v5.1.2.bin (if downloaded)
```

The application will automatically use these models when available.