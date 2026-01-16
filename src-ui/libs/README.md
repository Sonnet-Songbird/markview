# External Libraries

This directory should contain the following JavaScript libraries (downloaded locally for offline use):

## Required Files

### 1. marked.min.js (v11.1.1)
Download from: https://cdn.jsdelivr.net/npm/marked@11.1.1/marked.min.js
Save as: `marked.min.js`

### 2. highlight.min.js (v11.9.0)
Download from: https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/highlight.min.js
Save as: `highlight.min.js`

### 3. Highlight.js Styles
Create a `styles/` subdirectory and download:

#### github.min.css
Download from: https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github.min.css
Save as: `styles/github.min.css`

#### github-dark.min.css
Download from: https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github-dark.min.css
Save as: `styles/github-dark.min.css`

## Directory Structure

```
libs/
├── README.md (this file)
├── marked.min.js
├── highlight.min.js
└── styles/
    ├── github.min.css
    └── github-dark.min.css
```

## Download Instructions

You can download these files manually or use the following commands:

### Windows (PowerShell)
```powershell
# Create styles directory
New-Item -ItemType Directory -Force -Path "styles"

# Download files
Invoke-WebRequest -Uri "https://cdn.jsdelivr.net/npm/marked@11.1.1/marked.min.js" -OutFile "marked.min.js"
Invoke-WebRequest -Uri "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/highlight.min.js" -OutFile "highlight.min.js"
Invoke-WebRequest -Uri "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github.min.css" -OutFile "styles/github.min.css"
Invoke-WebRequest -Uri "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github-dark.min.css" -OutFile "styles/github-dark.min.css"
```

### Linux/macOS
```bash
# Create styles directory
mkdir -p styles

# Download files
curl -o marked.min.js https://cdn.jsdelivr.net/npm/marked@11.1.1/marked.min.js
curl -o highlight.min.js https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/highlight.min.js
curl -o styles/github.min.css https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github.min.css
curl -o styles/github-dark.min.css https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11.9.0/build/styles/github-dark.min.css
```

## Why Local Libraries?

MarkView is designed to work completely offline without internet connection. All external dependencies are included locally in the application bundle.
