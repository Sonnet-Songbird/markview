/**
 * Application state management
 */

class AppState {
    constructor() {
        this.state = {
            currentFile: null,
            fileTree: null,
            searchResults: [],
            theme: localStorage.getItem('theme') || 'light',
        };
        this.listeners = new Set();
    }

    /**
     * Get current state
     * @returns {Object} Current state
     */
    getState() {
        return { ...this.state };
    }

    /**
     * Update state
     * @param {Object} updates - State updates
     */
    setState(updates) {
        this.state = { ...this.state, ...updates };
        this.notify();
    }

    /**
     * Subscribe to state changes
     * @param {Function} listener - Listener function
     */
    subscribe(listener) {
        this.listeners.add(listener);
        return () => this.listeners.delete(listener);
    }

    /**
     * Notify all listeners
     */
    notify() {
        this.listeners.forEach(listener => listener(this.state));
    }

    /**
     * Get current file
     * @returns {string|null} Current file path
     */
    getCurrentFile() {
        return this.state.currentFile;
    }

    /**
     * Set current file
     * @param {string|null} filePath - File path
     */
    setCurrentFile(filePath) {
        this.setState({ currentFile: filePath });
    }

    /**
     * Get file tree
     * @returns {Object|null} File tree
     */
    getFileTree() {
        return this.state.fileTree;
    }

    /**
     * Set file tree
     * @param {Object} fileTree - File tree data
     */
    setFileTree(fileTree) {
        this.setState({ fileTree });
    }

    /**
     * Get search results
     * @returns {Array} Search results
     */
    getSearchResults() {
        return this.state.searchResults;
    }

    /**
     * Set search results
     * @param {Array} results - Search results
     */
    setSearchResults(results) {
        this.setState({ searchResults: results });
    }

    /**
     * Get theme
     * @returns {string} Current theme
     */
    getTheme() {
        return this.state.theme;
    }

    /**
     * Set theme
     * @param {string} theme - Theme name
     */
    setTheme(theme) {
        this.setState({ theme });
        localStorage.setItem('theme', theme);
    }
}

// Export singleton instance
export const appState = new AppState();
