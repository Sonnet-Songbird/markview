import { toggleElement, showToast } from './utils.js';
import { readFile, openExternal } from './api.js';
import { t } from './i18n.js';

let tabs = [];
let activeTabId = null;
let tabIdCounter = 0;

export function initTabs() {
    const tabBar = document.getElementById('tab-bar');
    const welcome = document.getElementById('viewer-welcome');

    toggleElement(tabBar, false);
    toggleElement(welcome, true);
}

function renderMarkdownViewer(content) {
    const viewer = document.createElement('div');
    viewer.className = 'markdown-content';
    viewer.innerHTML = marked.parse(content);

    if (window.hljs) {
        viewer.querySelectorAll('pre code').forEach((block) => {
            window.hljs.highlightElement(block);
        });
    }

    viewer.addEventListener('click', (e) => {
        const link = e.target.closest('a');
        if (link && link.href) {
            e.preventDefault();
            openExternal(link.href);
        }
    });

    return viewer;
}

/**
 * Create a new tab
 * @param {Object} options - Tab options
 * @param {string} options.title - Tab title
 * @param {string} options.type - Tab type ('markdown' or 'iframe')
 * @param {string} options.content - Content (markdown text or URL)
 * @param {string} [options.icon] - Tab icon
 * @returns {string} Tab ID
 */
export function createTab({ title, type, content, icon = null }) {
    const tabId = `tab-${tabIdCounter++}`;

    // Create tab object
    const tab = {
        id: tabId,
        title,
        type,
        content,
        icon: icon || (type === 'markdown' ? '📄' : '🌐')
    };

    tabs.push(tab);

    // Render tab
    renderTab(tab);
    renderTabPane(tab);

    // Show tab bar if this is the first tab
    if (tabs.length === 1) {
        const tabBar = document.getElementById('tab-bar');
        const welcome = document.getElementById('viewer-welcome');
        toggleElement(tabBar, true);
        toggleElement(welcome, false);
    }

    // Activate this tab
    activateTab(tabId);

    return tabId;
}

/**
 * Render a tab button
 * @param {Object} tab - Tab object
 */
function renderTab(tab) {
    const tabList = document.getElementById('tab-list');

    const tabElement = document.createElement('div');
    tabElement.className = 'tab';
    tabElement.dataset.tabId = tab.id;

    const icon = document.createElement('span');
    icon.className = 'tab-icon';
    icon.textContent = tab.icon;
    tabElement.appendChild(icon);

    const title = document.createElement('span');
    title.className = 'tab-title';
    title.textContent = tab.title;
    title.title = tab.title; // Tooltip
    tabElement.appendChild(title);

    const closeBtn = document.createElement('span');
    closeBtn.className = 'tab-close';
    closeBtn.addEventListener('click', (e) => {
        e.stopPropagation();
        closeTab(tab.id);
    });
    tabElement.appendChild(closeBtn);

    // Click to activate tab
    tabElement.addEventListener('click', () => {
        activateTab(tab.id);
    });

    // Middle click (wheel click) to close tab
    tabElement.addEventListener('auxclick', (e) => {
        if (e.button === 1) { // Middle mouse button
            e.preventDefault();
            closeTab(tab.id);
        }
    });

    tabList.appendChild(tabElement);
}

/**
 * Render a tab pane
 * @param {Object} tab - Tab object
 */
function renderTabPane(tab) {
    const tabContents = document.getElementById('tab-contents');

    const pane = document.createElement('div');
    pane.className = 'tab-pane';
    pane.dataset.tabId = tab.id;

    if (tab.type === 'markdown') {
        pane.appendChild(renderMarkdownViewer(tab.content));
    } else if (tab.type === 'iframe') {
        const iframe = document.createElement('iframe');
        iframe.src = tab.content;
        iframe.sandbox = 'allow-same-origin allow-scripts allow-forms allow-popups';
        pane.appendChild(iframe);
    }

    tabContents.appendChild(pane);
}

/**
 * Activate a tab
 * @param {string} tabId - Tab ID
 */
export function activateTab(tabId) {
    if (activeTabId === tabId) return;

    activeTabId = tabId;

    // Update tab buttons
    document.querySelectorAll('.tab').forEach(tab => {
        if (tab.dataset.tabId === tabId) {
            tab.classList.add('active');
            // Scroll into view
            tab.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'center' });
        } else {
            tab.classList.remove('active');
        }
    });

    // Update tab panes
    document.querySelectorAll('.tab-pane').forEach(pane => {
        if (pane.dataset.tabId === tabId) {
            pane.classList.add('active');
        } else {
            pane.classList.remove('active');
        }
    });
}

/**
 * Close a tab
 * @param {string} tabId - Tab ID
 */
export function closeTab(tabId) {
    const index = tabs.findIndex(t => t.id === tabId);
    if (index === -1) return;

    // Remove from array
    tabs.splice(index, 1);

    // Remove DOM elements
    const tabElement = document.querySelector(`.tab[data-tab-id="${tabId}"]`);
    const paneElement = document.querySelector(`.tab-pane[data-tab-id="${tabId}"]`);
    if (tabElement) tabElement.remove();
    if (paneElement) paneElement.remove();

    // If this was the active tab, activate another
    if (activeTabId === tabId) {
        if (tabs.length > 0) {
            // Activate the tab at the same index, or the last one
            const newIndex = Math.min(index, tabs.length - 1);
            activateTab(tabs[newIndex].id);
        } else {
            // No tabs left, show welcome screen
            activeTabId = null;
            const tabBar = document.getElementById('tab-bar');
            const welcome = document.getElementById('viewer-welcome');
            toggleElement(tabBar, false);
            toggleElement(welcome, true);
        }
    }
}

/**
 * Open a markdown file in a tab
 * @param {string} path - File path
 * @param {string} fileName - File name
 * @param {boolean} forceNewTab - Force opening in new tab (default: false)
 */
export async function openMarkdownFile(path, fileName, forceNewTab = false) {
    try {
        // Check if already open
        const existingTab = tabs.find(t => t.path === path);
        if (existingTab && !forceNewTab) {
            activateTab(existingTab.id);
            return;
        }

        let content = await readFile(path);

        // Replace encoding warning token with localized message
        if (content.includes('[ENCODING_WARNING]')) {
            content = content.replace('[ENCODING_WARNING]', t('encodingWarning'));
        }

        // If not forcing new tab and there are existing tabs, update active tab
        if (!forceNewTab && activeTabId !== null) {
            updateActiveTab(path, fileName, content);
        } else {
            // Create new tab
            const tab = createTab({
                title: fileName,
                type: 'markdown',
                content: content,
                icon: '📄'
            });

            // Store path for reference
            const tabObj = tabs.find(t => t.id === tab);
            if (tabObj) {
                tabObj.path = path;
            }
        }

    } catch (error) {
        console.error('Failed to open file:', error);
        showToast(`${t('errorTitle')}: ${error}`, 'error');
    }
}

/**
 * Update the active tab with new content
 * @param {string} path - File path
 * @param {string} fileName - File name
 * @param {string} content - Markdown content
 */
function updateActiveTab(path, fileName, content) {
    const activeTab = tabs.find(t => t.id === activeTabId);
    if (!activeTab) return;

    // Update tab object
    activeTab.path = path;
    activeTab.title = fileName;
    activeTab.content = content;
    activeTab.type = 'markdown';
    activeTab.icon = '📄';

    // Update tab button
    const tabElement = document.querySelector(`.tab[data-tab-id="${activeTabId}"]`);
    if (tabElement) {
        const titleElement = tabElement.querySelector('.tab-title');
        const iconElement = tabElement.querySelector('.tab-icon');
        if (titleElement) titleElement.textContent = fileName;
        if (iconElement) iconElement.textContent = '📄';
    }

    const pane = document.querySelector(`.tab-pane[data-tab-id="${activeTabId}"]`);
    if (pane) {
        pane.innerHTML = '';
        pane.appendChild(renderMarkdownViewer(content));
    }
}

/**
 * Get active tab
 * @returns {Object|null} Active tab object
 */
export function getActiveTab() {
    return tabs.find(t => t.id === activeTabId) || null;
}

/**
 * Get all tabs
 * @returns {Array} Array of tab objects
 */
export function getAllTabs() {
    return tabs;
}
