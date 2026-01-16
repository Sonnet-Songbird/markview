/**
 * Internationalization (i18n) module
 */

const translations = {
    ko: {
        // App general
        appTitle: 'MarkView',

        // Header
        searchTooltip: '검색 (Ctrl+F)',
        themeTooltip: '다크 모드 전환 (Ctrl+D)',

        // Explorer
        filesTitle: '파일',
        refreshTooltip: '새로고침',
        loadingFiles: '파일 로딩 중',
        noFilesFound: '마크다운 파일을 찾을 수 없습니다',

        // Viewer
        welcomeTitle: 'MarkView에 오신 것을 환영합니다',
        welcomeMessage: '사이드바에서 마크다운 파일을 선택하여 시작하세요',
        loadingFile: '파일 로딩 중',

        // Search
        searchPlaceholder: '파일과 내용 검색...',
        searchClose: '닫기 (Esc)',
        searching: '검색 중',
        noResults: '결과를 찾을 수 없습니다',

        // Errors
        errorTitle: '파일을 읽을 수 없습니다',
        errorRefresh: '새로고침',
        errorSuggestionEncoding: '💡 이 파일은 UTF-8 인코딩이 아닐 수 있습니다. 파일을 UTF-8로 변환하거나, 텍스트 에디터에서 다시 저장해보세요.',
        errorSuggestionSize: '💡 파일 크기가 10MB를 초과합니다. 더 작은 파일로 분할해보세요.',
        errorSuggestionNotFound: '💡 파일이 삭제되었거나 이동되었을 수 있습니다. 파일 목록을 새로고침해보세요.',
        errorSuggestionGeneric: '💡 파일에 접근할 수 없습니다. 파일 권한을 확인하거나 관리자 권한으로 실행해보세요.',
        encodingWarning: '⚠️ 경고: 이 파일의 인코딩을 자동으로 감지하지 못했습니다. 일부 문자가 올바르게 표시되지 않을 수 있습니다.',

        // Init errors
        initErrorTitle: '초기화 실패',
        initErrorMessage: '애플리케이션을 초기화하지 못했습니다',
    },

    en: {
        // App general
        appTitle: 'MarkView',

        // Header
        searchTooltip: 'Search (Ctrl+F)',
        themeTooltip: 'Toggle dark mode (Ctrl+D)',

        // Explorer
        filesTitle: 'Files',
        refreshTooltip: 'Refresh',
        loadingFiles: 'Loading files',
        noFilesFound: 'No markdown files found',

        // Viewer
        welcomeTitle: 'Welcome to MarkView',
        welcomeMessage: 'Select a markdown file from the sidebar to start viewing',
        loadingFile: 'Loading file',

        // Search
        searchPlaceholder: 'Search files and content...',
        searchClose: 'Close (Esc)',
        searching: 'Searching',
        noResults: 'No results found',

        // Errors
        errorTitle: 'Failed to read file',
        errorRefresh: 'Refresh',
        errorSuggestionEncoding: '💡 This file may not be UTF-8 encoded. Try converting the file to UTF-8 or re-saving it in a text editor.',
        errorSuggestionSize: '💡 File size exceeds 10MB. Try splitting it into smaller files.',
        errorSuggestionNotFound: '💡 The file may have been deleted or moved. Try refreshing the file list.',
        errorSuggestionGeneric: '💡 Cannot access the file. Check file permissions or try running with administrator privileges.',
        encodingWarning: '⚠️ Warning: Could not detect file encoding. Some characters may not display correctly.',

        // Init errors
        initErrorTitle: 'Initialization Failed',
        initErrorMessage: 'Failed to initialize application',
    },

    ja: {
        // App general
        appTitle: 'MarkView',

        // Header
        searchTooltip: '検索 (Ctrl+F)',
        themeTooltip: 'ダークモード切替 (Ctrl+D)',

        // Explorer
        filesTitle: 'ファイル',
        refreshTooltip: '更新',
        loadingFiles: 'ファイル読込中',
        noFilesFound: 'マークダウンファイルが見つかりません',

        // Viewer
        welcomeTitle: 'MarkViewへようこそ',
        welcomeMessage: 'サイドバーからマークダウンファイルを選択して開始してください',
        loadingFile: 'ファイル読込中',

        // Search
        searchPlaceholder: 'ファイルと内容を検索...',
        searchClose: '閉じる (Esc)',
        searching: '検索中',
        noResults: '結果が見つかりません',

        // Errors
        errorTitle: 'ファイルを読み込めません',
        errorRefresh: '更新',
        errorSuggestionEncoding: '💡 このファイルはUTF-8エンコードではない可能性があります。ファイルをUTF-8に変換するか、テキストエディタで再保存してみてください。',
        errorSuggestionSize: '💡 ファイルサイズが10MBを超えています。より小さなファイルに分割してみてください。',
        errorSuggestionNotFound: '💡 ファイルが削除または移動された可能性があります。ファイルリストを更新してみてください。',
        errorSuggestionGeneric: '💡 ファイルにアクセスできません。ファイル権限を確認するか、管理者権限で実行してみてください。',
        encodingWarning: '⚠️ 警告: ファイルのエンコーディングを自動検出できませんでした。一部の文字が正しく表示されない可能性があります。',

        // Init errors
        initErrorTitle: '初期化失敗',
        initErrorMessage: 'アプリケーションの初期化に失敗しました',
    }
};

// Detect system locale
function detectLocale() {
    const lang = navigator.language || navigator.userLanguage;

    // Match language code (e.g., 'ko', 'ko-KR', 'en-US', 'ja-JP')
    if (lang.startsWith('ko')) return 'ko';
    if (lang.startsWith('ja')) return 'ja';
    return 'en'; // Default to English
}

// Current locale
let currentLocale = detectLocale();

/**
 * Get localized string
 * @param {string} key - Translation key
 * @returns {string} Localized string
 */
export function t(key) {
    const translation = translations[currentLocale];
    if (translation && translation[key]) {
        return translation[key];
    }

    // Fallback to English
    const fallback = translations['en'];
    if (fallback && fallback[key]) {
        return fallback[key];
    }

    // Return key if no translation found
    return key;
}

/**
 * Set current locale
 * @param {string} locale - Locale code ('ko', 'en', 'ja')
 */
export function setLocale(locale) {
    if (translations[locale]) {
        currentLocale = locale;
        localStorage.setItem('locale', locale);
    }
}

/**
 * Get current locale
 * @returns {string} Current locale code
 */
export function getLocale() {
    return currentLocale;
}

/**
 * Initialize i18n from saved locale
 */
export function initI18n() {
    const savedLocale = localStorage.getItem('locale');
    if (savedLocale && translations[savedLocale]) {
        currentLocale = savedLocale;
    }
}
