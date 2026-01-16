/**
 * Main application entry point
 */

import { initTheme } from './theme.js';
import { initExplorer } from './explorer.js';
import { initViewer } from './viewer.js';
import { initSearch } from './search.js';
import { initI18n, t } from './i18n.js';
import { initTabs } from './tabs.js';
import { showToast } from './utils.js';

/**
 * Apply translations to DOM
 */
function applyTranslations() {
    // Apply text content translations
    document.querySelectorAll('[data-i18n]').forEach(element => {
        const key = element.getAttribute('data-i18n');
        element.textContent = t(key);
    });

    // Apply title translations
    document.querySelectorAll('[data-i18n-title]').forEach(element => {
        const key = element.getAttribute('data-i18n-title');
        element.title = t(key);
    });

    // Apply placeholder translations
    document.querySelectorAll('[data-i18n-placeholder]').forEach(element => {
        const key = element.getAttribute('data-i18n-placeholder');
        element.placeholder = t(key);
    });
}

/**
 * Initialize application
 */
async function init() {
    try {
        console.log('Initializing MarkView...');

        // Initialize i18n first
        initI18n();
        applyTranslations();

        // Check if Tauri API is available
        if (!window.__TAURI__ || !window.__TAURI__.core) {
            throw new Error('Tauri API not available');
        }

        // Initialize components
        initTheme();
        initTabs();
        initViewer();
        initSearch();
        await initExplorer();

        console.log('MarkView initialized successfully');
    } catch (error) {
        console.error('Failed to initialize application:', error);
        showToast(`${t('initErrorTitle')}: ${error.message}`, 'error');
    }
}

// Run on DOM ready
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
} else {
    init();
}
