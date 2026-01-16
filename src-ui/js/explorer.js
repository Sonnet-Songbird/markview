import { appState } from './state.js';
import { scanDirectory, onFileEvent } from './api.js';
import { toggleElement, showToast } from './utils.js';
import { openMarkdownFile } from './tabs.js';

let selectedElement = null;

export async function initExplorer() {
    const fileTree = document.getElementById('file-tree');
    const loading = document.getElementById('explorer-loading');
    const empty = document.getElementById('explorer-empty');
    const refreshBtn = document.getElementById('refresh-btn');

    if (!fileTree || !loading || !empty || !refreshBtn) {
        throw new Error('Required explorer elements not found');
    }

    await loadFileTree();

    refreshBtn.addEventListener('click', async () => {
        await loadFileTree();
    });

    setupFileWatcher();
    setupKeyboardShortcuts(refreshBtn);
}

function setupKeyboardShortcuts(refreshBtn) {
    document.addEventListener('keydown', (e) => {
        if ((e.ctrlKey || e.metaKey) && e.key === 'r') {
            e.preventDefault();
            refreshBtn.click();
        }
    });
}

/**
 * Load file tree
 */
async function loadFileTree() {
    const fileTree = document.getElementById('file-tree');
    const loading = document.getElementById('explorer-loading');
    const empty = document.getElementById('explorer-empty');

    try {
        toggleElement(loading, true);
        toggleElement(fileTree, false);
        toggleElement(empty, false);

        const tree = await scanDirectory();
        appState.setFileTree(tree);

        if (tree.total_files === 0) {
            toggleElement(empty, true);
            toggleElement(loading, false);
        } else {
            renderFileTree(tree.root);
            toggleElement(fileTree, true);
            toggleElement(loading, false);
        }
    } catch (error) {
        console.error('Failed to load file tree:', error);
        showToast('Failed to load files: ' + error, 'error');
        toggleElement(loading, false);
        toggleElement(empty, true);
    }
}

/**
 * Render file tree
 * @param {Object} node - Root node
 */
function renderFileTree(node) {
    const fileTree = document.getElementById('file-tree');
    fileTree.innerHTML = '';

    if (node.children && node.children.length > 0) {
        const ul = renderNode(node, true);
        fileTree.appendChild(ul);
    }
}

/**
 * Render a single node
 * @param {Object} node - Node to render
 * @param {boolean} isRoot - Whether this is the root node
 * @returns {HTMLElement} Rendered node
 */
function renderNode(node, isRoot = false) {
    if (isRoot) {
        // For root, just render children
        const ul = document.createElement('ul');
        ul.className = 'tree-children';
        node.children.forEach(child => {
            ul.appendChild(renderNode(child));
        });
        return ul;
    }

    const li = document.createElement('li');
    li.className = 'tree-node';

    const item = document.createElement('div');
    item.className = 'tree-item';
    item.dataset.path = node.path;

    if (node.is_dir) {
        const toggle = document.createElement('span');
        toggle.className = 'tree-item-toggle';
        item.appendChild(toggle);

        const icon = document.createElement('span');
        icon.className = 'tree-item-icon icon-folder';
        icon.textContent = '📁';
        item.appendChild(icon);

        // Make entire directory item clickable
        item.addEventListener('click', () => {
            toggleDirectory(li, toggle, icon);
        });
    } else {
        const spacer = document.createElement('span');
        spacer.style.width = '16px';
        spacer.style.marginRight = 'var(--spacing-xs)';
        item.appendChild(spacer);

        const icon = document.createElement('span');
        icon.className = 'tree-item-icon icon-file';
        icon.textContent = '📄';
        item.appendChild(icon);

        // Left click - open in current tab
        item.addEventListener('click', () => {
            selectFile(item, node.path, node.name, false);
        });

        // Middle click (wheel click) - open in new tab
        item.addEventListener('auxclick', (e) => {
            if (e.button === 1) { // Middle mouse button
                e.preventDefault();
                selectFile(item, node.path, node.name, true);
            }
        });
    }

    const name = document.createElement('span');
    name.className = 'tree-item-name';
    name.textContent = node.name;
    name.title = node.path; // Show full path on hover
    item.appendChild(name);

    li.appendChild(item);

    // Add children for directories
    if (node.is_dir && node.children && node.children.length > 0) {
        const ul = document.createElement('ul');
        ul.className = 'tree-children collapsed';
        node.children.forEach(child => {
            ul.appendChild(renderNode(child));
        });
        li.appendChild(ul);
    }

    return li;
}

/**
 * Toggle directory expand/collapse
 * @param {HTMLElement} li - List item element
 * @param {HTMLElement} toggle - Toggle element
 * @param {HTMLElement} icon - Folder icon element
 */
function toggleDirectory(li, toggle, icon) {
    const children = li.querySelector('.tree-children');
    if (children) {
        const isExpanded = children.classList.toggle('collapsed');
        toggle.classList.toggle('expanded');

        // Change folder icon based on state
        if (icon) {
            icon.textContent = isExpanded ? '📁' : '📂';
        }
    }
}

/**
 * Select a file
 * @param {HTMLElement} element - Tree item element
 * @param {string} path - File path
 * @param {string} name - File name
 * @param {boolean} forceNewTab - Force opening in new tab
 */
function selectFile(element, path, name, forceNewTab) {
    // Deselect previous
    if (selectedElement) {
        selectedElement.classList.remove('selected');
    }

    // Select new
    element.classList.add('selected');
    selectedElement = element;

    // Open file in tab (current or new)
    openMarkdownFile(path, name, forceNewTab);
}

/**
 * Set up file watcher
 */
async function setupFileWatcher() {
    try {
        // Start watching
        await import('./api.js').then(api => api.startWatching());

        // Listen for file events
        onFileEvent('file-created', () => loadFileTree());
        onFileEvent('file-modified', () => {
            // If the current file was modified, it will be handled by viewer
        });
        onFileEvent('file-deleted', () => loadFileTree());
    } catch (error) {
        console.error('Failed to set up file watcher:', error);
    }
}
