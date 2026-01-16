import { onFileEvent } from './api.js';
import { getAllTabs } from './tabs.js';

export function initViewer() {
    if (window.marked) {
        marked.setOptions({
            breaks: true,
            gfm: true,
            headerIds: true,
            highlight: function(code, lang) {
                if (lang && window.hljs.getLanguage(lang)) {
                    try {
                        return window.hljs.highlight(code, { language: lang }).value;
                    } catch (err) {
                        console.error('Highlight error:', err);
                    }
                }
                return window.hljs.highlightAuto(code).value;
            }
        });
    }

    onFileEvent('file-modified', (path) => {
        const tabs = getAllTabs();
        const tab = tabs.find(t => t.path === path);
    });
}
