/**
 * Theme management
 */

import { appState } from './state.js';

/**
 * Initialize theme
 */
export function initTheme() {
    const theme = appState.getTheme();
    applyTheme(theme);

    // Set up theme toggle button
    const toggleBtn = document.getElementById('theme-toggle');
    const themeIcon = document.getElementById('theme-icon');

    toggleBtn.addEventListener('click', () => {
        const currentTheme = appState.getTheme();
        const newTheme = currentTheme === 'light' ? 'dark' : 'light';
        appState.setTheme(newTheme);
        applyTheme(newTheme);
        updateThemeIcon(newTheme, themeIcon);
    });

    // Keyboard shortcut (Ctrl/Cmd + D)
    document.addEventListener('keydown', (e) => {
        if ((e.ctrlKey || e.metaKey) && e.key === 'd') {
            e.preventDefault();
            toggleBtn.click();
        }
    });

    updateThemeIcon(theme, themeIcon);
}

/**
 * Apply theme
 * @param {string} theme - Theme name
 */
function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);

    // Toggle highlight.js theme
    const lightTheme = document.getElementById('highlight-light');
    const darkTheme = document.getElementById('highlight-dark');

    if (theme === 'dark') {
        lightTheme.disabled = true;
        darkTheme.disabled = false;
    } else {
        lightTheme.disabled = false;
        darkTheme.disabled = true;
    }
}

/**
 * Update theme icon
 * @param {string} theme - Theme name
 * @param {HTMLElement} icon - Icon element
 */
function updateThemeIcon(theme, icon) {
    icon.textContent = theme === 'light' ? '🌙' : '☀️';
}
