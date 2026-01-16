/**
 * Tests for state.js module
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { appState } from '../state.js';

describe('AppState', () => {
  beforeEach(() => {
    // Reset state before each test
    appState.state = {
      currentFile: null,
      fileTree: null,
      searchResults: [],
      theme: 'light',
    };
    appState.listeners.clear();
    localStorage.clear();
  });

  describe('getState', () => {
    it('should return current state', () => {
      const state = appState.getState();

      expect(state).toHaveProperty('currentFile');
      expect(state).toHaveProperty('fileTree');
      expect(state).toHaveProperty('searchResults');
      expect(state).toHaveProperty('theme');
    });

    it('should return a copy of state (immutability)', () => {
      const state1 = appState.getState();
      const state2 = appState.getState();

      expect(state1).not.toBe(state2);
      expect(state1).toEqual(state2);
    });

    it('should not allow external modification of state', () => {
      const state = appState.getState();
      state.currentFile = '/modified/path';

      expect(appState.getState().currentFile).toBeNull();
    });
  });

  describe('setState', () => {
    it('should update state with new values', () => {
      appState.setState({ currentFile: '/test/file.md' });

      expect(appState.state.currentFile).toBe('/test/file.md');
    });

    it('should merge updates with existing state', () => {
      appState.setState({ currentFile: '/test/file.md' });
      appState.setState({ theme: 'dark' });

      expect(appState.state.currentFile).toBe('/test/file.md');
      expect(appState.state.theme).toBe('dark');
    });

    it('should notify listeners on state change', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setState({ currentFile: '/test/file.md' });

      expect(listener).toHaveBeenCalledTimes(1);
      expect(listener).toHaveBeenCalledWith(appState.state);
    });

    it('should handle multiple state updates', () => {
      appState.setState({ currentFile: '/test1.md' });
      appState.setState({ currentFile: '/test2.md' });

      expect(appState.state.currentFile).toBe('/test2.md');
    });

    it('should handle empty updates', () => {
      const initialState = appState.getState();
      appState.setState({});

      expect(appState.getState()).toEqual(initialState);
    });
  });

  describe('subscribe', () => {
    it('should add listener', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      expect(appState.listeners.has(listener)).toBe(true);
    });

    it('should return unsubscribe function', () => {
      const listener = vi.fn();
      const unsubscribe = appState.subscribe(listener);

      expect(typeof unsubscribe).toBe('function');
    });

    it('should allow unsubscribing', () => {
      const listener = vi.fn();
      const unsubscribe = appState.subscribe(listener);

      unsubscribe();

      expect(appState.listeners.has(listener)).toBe(false);
    });

    it('should not notify unsubscribed listeners', () => {
      const listener = vi.fn();
      const unsubscribe = appState.subscribe(listener);

      unsubscribe();
      appState.setState({ currentFile: '/test/file.md' });

      expect(listener).not.toHaveBeenCalled();
    });

    it('should handle multiple listeners', () => {
      const listener1 = vi.fn();
      const listener2 = vi.fn();

      appState.subscribe(listener1);
      appState.subscribe(listener2);

      appState.setState({ currentFile: '/test/file.md' });

      expect(listener1).toHaveBeenCalledTimes(1);
      expect(listener2).toHaveBeenCalledTimes(1);
    });

    it('should pass current state to listeners', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setState({ currentFile: '/test/file.md' });

      expect(listener).toHaveBeenCalledWith(
        expect.objectContaining({ currentFile: '/test/file.md' })
      );
    });
  });

  describe('notify', () => {
    it('should call all listeners', () => {
      const listener1 = vi.fn();
      const listener2 = vi.fn();
      const listener3 = vi.fn();

      appState.subscribe(listener1);
      appState.subscribe(listener2);
      appState.subscribe(listener3);

      appState.notify();

      expect(listener1).toHaveBeenCalledTimes(1);
      expect(listener2).toHaveBeenCalledTimes(1);
      expect(listener3).toHaveBeenCalledTimes(1);
    });

    it('should handle listeners that throw errors', () => {
      const errorListener = vi.fn(() => {
        throw new Error('Listener error');
      });
      const normalListener = vi.fn();

      appState.subscribe(errorListener);
      appState.subscribe(normalListener);

      expect(() => appState.notify()).toThrow();
    });
  });

  describe('getCurrentFile', () => {
    it('should return null initially', () => {
      expect(appState.getCurrentFile()).toBeNull();
    });

    it('should return current file path', () => {
      appState.state.currentFile = '/test/file.md';

      expect(appState.getCurrentFile()).toBe('/test/file.md');
    });
  });

  describe('setCurrentFile', () => {
    it('should set current file', () => {
      appState.setCurrentFile('/test/file.md');

      expect(appState.state.currentFile).toBe('/test/file.md');
    });

    it('should notify listeners', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setCurrentFile('/test/file.md');

      expect(listener).toHaveBeenCalledTimes(1);
    });

    it('should handle null file path', () => {
      appState.setCurrentFile(null);

      expect(appState.state.currentFile).toBeNull();
    });
  });

  describe('getFileTree', () => {
    it('should return null initially', () => {
      expect(appState.getFileTree()).toBeNull();
    });

    it('should return file tree', () => {
      const tree = { root: { name: 'root', children: [] } };
      appState.state.fileTree = tree;

      expect(appState.getFileTree()).toBe(tree);
    });
  });

  describe('setFileTree', () => {
    it('should set file tree', () => {
      const tree = { root: { name: 'root', children: [] } };
      appState.setFileTree(tree);

      expect(appState.state.fileTree).toBe(tree);
    });

    it('should notify listeners', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setFileTree({ root: {} });

      expect(listener).toHaveBeenCalledTimes(1);
    });
  });

  describe('getSearchResults', () => {
    it('should return empty array initially', () => {
      expect(appState.getSearchResults()).toEqual([]);
    });

    it('should return search results', () => {
      const results = [{ path: '/test.md', name: 'test.md' }];
      appState.state.searchResults = results;

      expect(appState.getSearchResults()).toBe(results);
    });
  });

  describe('setSearchResults', () => {
    it('should set search results', () => {
      const results = [{ path: '/test.md', name: 'test.md' }];
      appState.setSearchResults(results);

      expect(appState.state.searchResults).toBe(results);
    });

    it('should handle empty array', () => {
      appState.setSearchResults([]);

      expect(appState.state.searchResults).toEqual([]);
    });

    it('should notify listeners', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setSearchResults([]);

      expect(listener).toHaveBeenCalledTimes(1);
    });
  });

  describe('getTheme', () => {
    it('should return default theme', () => {
      expect(appState.getTheme()).toBe('light');
    });

    it('should return current theme', () => {
      appState.state.theme = 'dark';

      expect(appState.getTheme()).toBe('dark');
    });
  });

  describe('setTheme', () => {
    it('should set theme', () => {
      appState.setTheme('dark');

      expect(appState.state.theme).toBe('dark');
    });

    it('should save theme to localStorage', () => {
      appState.setTheme('dark');

      expect(localStorage.getItem('theme')).toBe('dark');
    });

    it('should notify listeners', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setTheme('dark');

      expect(listener).toHaveBeenCalledTimes(1);
    });

    it('should handle theme changes', () => {
      appState.setTheme('dark');
      appState.setTheme('light');

      expect(appState.state.theme).toBe('light');
      expect(localStorage.getItem('theme')).toBe('light');
    });
  });

  describe('Integration tests', () => {
    it('should handle complex state updates', () => {
      const listener = vi.fn();
      appState.subscribe(listener);

      appState.setCurrentFile('/test1.md');
      appState.setFileTree({ root: {} });
      appState.setSearchResults([{ path: '/test.md' }]);
      appState.setTheme('dark');

      expect(listener).toHaveBeenCalledTimes(4);
      expect(appState.getState()).toEqual({
        currentFile: '/test1.md',
        fileTree: { root: {} },
        searchResults: [{ path: '/test.md' }],
        theme: 'dark',
      });
    });

    it('should handle multiple subscribers with state changes', () => {
      const listener1 = vi.fn();
      const listener2 = vi.fn();

      const unsub1 = appState.subscribe(listener1);
      appState.subscribe(listener2);

      appState.setCurrentFile('/test.md');
      expect(listener1).toHaveBeenCalledTimes(1);
      expect(listener2).toHaveBeenCalledTimes(1);

      unsub1();
      appState.setTheme('dark');
      expect(listener1).toHaveBeenCalledTimes(1);
      expect(listener2).toHaveBeenCalledTimes(2);
    });
  });
});
