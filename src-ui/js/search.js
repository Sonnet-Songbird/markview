/**
 * Search functionality
 */

import { appState } from './state.js';
import { searchCombined } from './api.js';
import { debounce, toggleElement, escapeHtml, escapeRegex } from './utils.js';

/**
 * Initialize search
 */
export function initSearch() {
    const searchBtn = document.getElementById('search-btn');
    const searchModal = document.getElementById('search-modal');
    const searchClose = document.getElementById('search-close');
    const searchInput = document.getElementById('search-input');
    const searchResults = document.getElementById('search-results');

    // Ensure search modal is hidden initially
    toggleElement(searchModal, false);

    // Open search modal
    searchBtn.addEventListener('click', () => {
        toggleElement(searchModal, true);
        searchInput.focus();
    });

    // Close search modal
    searchClose.addEventListener('click', () => {
        toggleElement(searchModal, false);
        searchInput.value = '';
        searchResults.innerHTML = '';
    });

    // Close on escape
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && !searchModal.hasAttribute('hidden')) {
            searchClose.click();
        }
    });

    // Close on background click
    searchModal.addEventListener('click', (e) => {
        if (e.target === searchModal) {
            searchClose.click();
        }
    });

    // Search on input (debounced)
    const debouncedSearch = debounce(async (query) => {
        if (query.trim().length < 2) {
            searchResults.innerHTML = '';
            return;
        }

        await performSearch(query);
    }, 300);

    searchInput.addEventListener('input', (e) => {
        debouncedSearch(e.target.value);
    });

    // Keyboard shortcut (Ctrl/Cmd + F)
    document.addEventListener('keydown', (e) => {
        if ((e.ctrlKey || e.metaKey) && e.key === 'f') {
            e.preventDefault();
            searchBtn.click();
        }
    });
}

/**
 * Perform search
 * @param {string} query - Search query
 */
async function performSearch(query) {
    const resultsContainer = document.getElementById('search-results');
    const loading = document.getElementById('search-loading');
    const empty = document.getElementById('search-empty');

    try {
        toggleElement(loading, true);
        toggleElement(empty, false);
        resultsContainer.innerHTML = '';

        const results = await searchCombined(query);
        appState.setSearchResults(results);

        toggleElement(loading, false);

        if (results.length === 0) {
            toggleElement(empty, true);
        } else {
            renderSearchResults(results, query);
        }
    } catch (error) {
        console.error('Search failed:', error);
        toggleElement(loading, false);
        toggleElement(empty, true);
    }
}

/**
 * Render search results
 * @param {Array} results - Search results
 * @param {string} query - Search query
 */
function renderSearchResults(results, query) {
    const resultsContainer = document.getElementById('search-results');
    resultsContainer.innerHTML = '';

    results.forEach(result => {
        const item = document.createElement('div');
        item.className = 'search-result-item';

        const name = document.createElement('div');
        name.className = 'search-result-name';
        name.textContent = result.name;
        item.appendChild(name);

        const path = document.createElement('div');
        path.className = 'search-result-path';
        path.textContent = result.path;
        item.appendChild(path);

        if (result.line_content) {
            const content = document.createElement('div');
            content.className = 'search-result-content';
            content.innerHTML = highlightMatch(result.line_content, query);
            item.appendChild(content);
        }

        item.addEventListener('click', () => {
            appState.setCurrentFile(result.path);
            document.getElementById('search-close').click();
        });

        resultsContainer.appendChild(item);
    });
}

/**
 * Highlight search matches in text
 * @param {string} text - Text to highlight
 * @param {string} query - Search query
 * @returns {string} HTML with highlighted matches
 */
function highlightMatch(text, query) {
    const escaped = escapeHtml(text);
    const queryRegexSafe = escapeRegex(escapeHtml(query));
    const regex = new RegExp(`(${queryRegexSafe})`, 'gi');
    return escaped.replace(regex, '<mark>$1</mark>');
}
