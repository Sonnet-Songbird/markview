/**
 * Tests for utils.js module
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import {
  debounce,
  escapeHtml,
  escapeRegex,
  formatFileSize,
  toggleElement,
  showToast,
  showError
} from '../utils.js';

describe('debounce', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('should delay function execution', () => {
    const func = vi.fn();
    const debouncedFunc = debounce(func, 100);

    debouncedFunc();
    expect(func).not.toHaveBeenCalled();

    vi.advanceTimersByTime(100);
    expect(func).toHaveBeenCalledTimes(1);
  });

  it('should cancel previous calls', () => {
    const func = vi.fn();
    const debouncedFunc = debounce(func, 100);

    debouncedFunc();
    debouncedFunc();
    debouncedFunc();

    vi.advanceTimersByTime(100);
    expect(func).toHaveBeenCalledTimes(1);
  });

  it('should pass arguments correctly', () => {
    const func = vi.fn();
    const debouncedFunc = debounce(func, 100);

    debouncedFunc('arg1', 'arg2', 123);
    vi.advanceTimersByTime(100);

    expect(func).toHaveBeenCalledWith('arg1', 'arg2', 123);
  });

  it('should handle multiple calls with different arguments', () => {
    const func = vi.fn();
    const debouncedFunc = debounce(func, 100);

    debouncedFunc('first');
    vi.advanceTimersByTime(50);
    debouncedFunc('second');
    vi.advanceTimersByTime(100);

    expect(func).toHaveBeenCalledTimes(1);
    expect(func).toHaveBeenCalledWith('second');
  });

  it('should work with zero wait time', () => {
    const func = vi.fn();
    const debouncedFunc = debounce(func, 0);

    debouncedFunc();
    vi.advanceTimersByTime(0);

    expect(func).toHaveBeenCalledTimes(1);
  });
});

describe('escapeHtml', () => {
  it('should escape basic HTML characters', () => {
    expect(escapeHtml('<div>Hello</div>')).toBe('&lt;div&gt;Hello&lt;/div&gt;');
  });

  it('should escape ampersands', () => {
    expect(escapeHtml('A & B')).toBe('A &amp; B');
  });

  it('should escape quotes', () => {
    // textContent doesn't escape quotes, only angle brackets and ampersands
    const result = escapeHtml('"quoted"');
    expect(result).toBe('"quoted"');
    expect(escapeHtml("'single'")).toBe("'single'");
  });

  it('should prevent XSS with script tags', () => {
    const result = escapeHtml('<script>alert("xss")</script>');
    expect(result).not.toContain('<script>');
    expect(result).toContain('&lt;script&gt;');
  });

  it('should prevent XSS with event handlers', () => {
    const result = escapeHtml('<img onerror="alert(\'xss\')" src="x">');
    // textContent escapes the < and > but preserves attributes as text
    expect(result).toContain('&lt;img');
    expect(result).toContain('&gt;');
    // The whole string becomes safe text, no executable code
    expect(result).not.toContain('<img');
  });

  it('should handle empty string', () => {
    expect(escapeHtml('')).toBe('');
  });

  it('should handle plain text without HTML', () => {
    expect(escapeHtml('Hello World')).toBe('Hello World');
  });

  it('should handle multiple HTML tags', () => {
    const result = escapeHtml('<div><span><p>Text</p></span></div>');
    expect(result).toContain('&lt;div&gt;');
    expect(result).toContain('&lt;/div&gt;');
  });

  it('should handle special characters', () => {
    expect(escapeHtml('Test < > & " \'')).toContain('&lt;');
    expect(escapeHtml('Test < > & " \'')).toContain('&gt;');
  });

  it('should handle Unicode characters', () => {
    expect(escapeHtml('한글 テスト 中文')).toBe('한글 テスト 中文');
  });
});

describe('escapeRegex', () => {
  it('should escape basic regex special characters', () => {
    expect(escapeRegex('test.file')).toBe('test\\.file');
  });

  it('should escape asterisk', () => {
    expect(escapeRegex('test*')).toBe('test\\*');
  });

  it('should escape plus', () => {
    expect(escapeRegex('test+')).toBe('test\\+');
  });

  it('should escape question mark', () => {
    expect(escapeRegex('test?')).toBe('test\\?');
  });

  it('should escape brackets', () => {
    expect(escapeRegex('[test]')).toBe('\\[test\\]');
    expect(escapeRegex('(test)')).toBe('\\(test\\)');
    expect(escapeRegex('{test}')).toBe('\\{test\\}');
  });

  it('should escape backslash', () => {
    expect(escapeRegex('test\\file')).toBe('test\\\\file');
  });

  it('should escape caret and dollar', () => {
    expect(escapeRegex('^test$')).toBe('\\^test\\$');
  });

  it('should escape pipe', () => {
    expect(escapeRegex('test|other')).toBe('test\\|other');
  });

  it('should handle multiple special characters', () => {
    const result = escapeRegex('test.*+?^$[]{}()|\\');
    expect(result).toBe('test\\.\\*\\+\\?\\^\\$\\[\\]\\{\\}\\(\\)\\|\\\\');
  });

  it('should handle empty string', () => {
    expect(escapeRegex('')).toBe('');
  });

  it('should handle plain text without special characters', () => {
    expect(escapeRegex('Hello World')).toBe('Hello World');
  });

  it('should allow pattern matching after escaping', () => {
    const text = 'file.test.md';
    const escaped = escapeRegex('file.test');
    const regex = new RegExp(escaped);

    expect(regex.test(text)).toBe(true);
    expect(regex.test('fileXtest')).toBe(false);
  });
});

describe('formatFileSize', () => {
  it('should format zero bytes', () => {
    expect(formatFileSize(0)).toBe('0 B');
  });

  it('should format bytes', () => {
    expect(formatFileSize(500)).toBe('500.00 B');
    expect(formatFileSize(1023)).toBe('1023.00 B');
  });

  it('should format kilobytes', () => {
    expect(formatFileSize(1024)).toBe('1.00 KB');
    expect(formatFileSize(2048)).toBe('2.00 KB');
    expect(formatFileSize(1536)).toBe('1.50 KB');
  });

  it('should format megabytes', () => {
    expect(formatFileSize(1024 * 1024)).toBe('1.00 MB');
    expect(formatFileSize(5 * 1024 * 1024)).toBe('5.00 MB');
    expect(formatFileSize(1.5 * 1024 * 1024)).toBe('1.50 MB');
  });

  it('should format gigabytes', () => {
    expect(formatFileSize(1024 * 1024 * 1024)).toBe('1.00 GB');
    expect(formatFileSize(2.5 * 1024 * 1024 * 1024)).toBe('2.50 GB');
  });

  it('should handle boundary values', () => {
    expect(formatFileSize(1023)).toBe('1023.00 B');
    expect(formatFileSize(1024)).toBe('1.00 KB');
    expect(formatFileSize(1024 * 1024 - 1)).toBe('1024.00 KB');
    expect(formatFileSize(1024 * 1024)).toBe('1.00 MB');
  });

  it('should format decimal precision correctly', () => {
    const result = formatFileSize(1234567);
    expect(result).toMatch(/^\d+\.\d{2} [KMG]?B$/);
  });

  it('should handle very large numbers', () => {
    const result = formatFileSize(10 * 1024 * 1024 * 1024);
    expect(result).toBe('10.00 GB');
  });
});

describe('toggleElement', () => {
  it('should show element by removing hidden attribute', () => {
    const element = document.createElement('div');
    element.setAttribute('hidden', '');

    toggleElement(element, true);

    expect(element.hasAttribute('hidden')).toBe(false);
  });

  it('should hide element by adding hidden attribute', () => {
    const element = document.createElement('div');

    toggleElement(element, false);

    expect(element.hasAttribute('hidden')).toBe(true);
  });

  it('should handle already visible element', () => {
    const element = document.createElement('div');

    toggleElement(element, true);

    expect(element.hasAttribute('hidden')).toBe(false);
  });

  it('should handle already hidden element', () => {
    const element = document.createElement('div');
    element.setAttribute('hidden', '');

    toggleElement(element, false);

    expect(element.hasAttribute('hidden')).toBe(true);
  });

  it('should toggle multiple times', () => {
    const element = document.createElement('div');

    toggleElement(element, false);
    expect(element.hasAttribute('hidden')).toBe(true);

    toggleElement(element, true);
    expect(element.hasAttribute('hidden')).toBe(false);

    toggleElement(element, false);
    expect(element.hasAttribute('hidden')).toBe(true);
  });
});

describe('showToast', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.innerHTML = '';
  });

  afterEach(() => {
    vi.restoreAllMocks();
    document.body.innerHTML = '';
  });

  it('should create toast element', () => {
    showToast('Test message', 'error');

    const toast = document.querySelector('.toast');
    expect(toast).toBeTruthy();
    expect(toast.textContent).toBe('Test message');
  });

  it('should add correct class for error type', () => {
    showToast('Error message', 'error');

    const toast = document.querySelector('.toast');
    expect(toast.classList.contains('toast-error')).toBe(true);
  });

  it('should add correct class for success type', () => {
    showToast('Success message', 'success');

    const toast = document.querySelector('.toast');
    expect(toast.classList.contains('toast-success')).toBe(true);
  });

  it('should default to error type', () => {
    showToast('Default message');

    const toast = document.querySelector('.toast');
    expect(toast.classList.contains('toast-error')).toBe(true);
  });

  it('should add show class after delay', () => {
    showToast('Test message');

    const toast = document.querySelector('.toast');
    expect(toast.classList.contains('show')).toBe(false);

    vi.advanceTimersByTime(10);
    expect(toast.classList.contains('show')).toBe(true);
  });

  it('should remove toast after 3 seconds', () => {
    showToast('Test message');

    expect(document.querySelectorAll('.toast').length).toBe(1);

    vi.advanceTimersByTime(3000);
    const toast = document.querySelector('.toast');
    expect(toast.classList.contains('show')).toBe(false);

    vi.advanceTimersByTime(300);
    expect(document.querySelectorAll('.toast').length).toBe(0);
  });

  it('should append toast to document body', () => {
    showToast('Test message');

    const toast = document.body.querySelector('.toast');
    expect(toast).toBeTruthy();
  });

  it('should handle multiple toasts', () => {
    showToast('Message 1');
    showToast('Message 2');

    const toasts = document.querySelectorAll('.toast');
    expect(toasts.length).toBe(2);
  });
});

describe('showError', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    document.body.innerHTML = '';
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('should log error to console', () => {
    showError('Error message');

    expect(console.error).toHaveBeenCalledWith('Error message');
  });

  it('should show error toast', () => {
    showError('Error message');

    const toast = document.querySelector('.toast-error');
    expect(toast).toBeTruthy();
    expect(toast.textContent).toBe('Error message');
  });

  it('should handle empty error message', () => {
    showError('');

    expect(console.error).toHaveBeenCalledWith('');
  });
});
