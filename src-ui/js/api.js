import { showError } from './utils.js';

const invoke = window.__TAURI__.core.invoke;
const event = window.__TAURI__.event;

/**
 * Get base path (executable directory)
 * @returns {Promise<string>} Base path
 */
export async function getBasePath() {
    try {
        return await invoke('get_base_path');
    } catch (error) {
        showError(`Failed to get base path: ${error}`);
        throw error;
    }
}

/**
 * Scan directory for markdown files
 * @param {string} [path] - Optional path to scan
 * @returns {Promise<Object>} File tree
 */
export async function scanDirectory(path = null) {
    try {
        return await invoke('scan_directory', { path });
    } catch (error) {
        showError(`Failed to scan directory: ${error}`);
        throw error;
    }
}

/**
 * Read file contents
 * @param {string} path - File path
 * @returns {Promise<string>} File contents
 */
export async function readFile(path) {
    try {
        return await invoke('read_file', { path });
    } catch (error) {
        showError(`Failed to read file: ${error}`);
        throw error;
    }
}

/**
 * Search files by name
 * @param {string} query - Search query
 * @param {string} [path] - Optional path to search in
 * @returns {Promise<Array>} Search results
 */
export async function searchFiles(query, path = null) {
    try {
        return await invoke('search_files', { query, path });
    } catch (error) {
        showError(`Failed to search files: ${error}`);
        throw error;
    }
}

/**
 * Search files by content
 * @param {string} query - Search query
 * @param {string} [path] - Optional path to search in
 * @returns {Promise<Array>} Search results
 */
export async function searchContent(query, path = null) {
    try {
        return await invoke('search_content', { query, path });
    } catch (error) {
        showError(`Failed to search content: ${error}`);
        throw error;
    }
}

/**
 * Combined search (filename and content)
 * @param {string} query - Search query
 * @param {string} [path] - Optional path to search in
 * @returns {Promise<Array>} Search results
 */
export async function searchCombined(query, path = null) {
    try {
        return await invoke('search_combined', { query, path });
    } catch (error) {
        showError(`Failed to search: ${error}`);
        throw error;
    }
}

/**
 * Start watching directory for changes
 * @param {string} [path] - Optional path to watch
 * @returns {Promise<void>}
 */
export async function startWatching(path = null) {
    try {
        await invoke('start_watching', { path });
    } catch (error) {
        showError(`Failed to start watching: ${error}`);
        throw error;
    }
}

/**
 * Listen for file change events
 * @param {string} eventName - Event name (file-created, file-modified, file-deleted)
 * @param {Function} handler - Event handler
 * @returns {Function} Unlisten function
 */
export async function onFileEvent(eventName, handler) {
    try {
        const unlisten = await event.listen(eventName, (event) => {
            handler(event.payload);
        });
        return unlisten;
    } catch (error) {
        console.warn(`Failed to setup event listener for ${eventName}:`, error);
        // Return a no-op function so code doesn't break
        return () => {};
    }
}

/**
 * Open URL in system default browser
 * @param {string} url - URL to open
 */
export async function openExternal(url) {
    try {
        await invoke('open_url', { url });
    } catch (error) {
        console.error('Failed to open URL:', error);
        showError(`Failed to open URL: ${error}`);
    }
}
