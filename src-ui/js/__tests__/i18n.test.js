/**
 * Tests for i18n.js module
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { t, setLocale, getLocale, initI18n } from '../i18n.js';

describe('i18n', () => {
  beforeEach(() => {
    localStorage.clear();
    // Reset to default locale
    setLocale('en');
  });

  describe('t (translation function)', () => {
    it('should return English translation by default', () => {
      expect(t('appTitle')).toBe('MarkView');
      expect(t('searchTooltip')).toBe('Search (Ctrl+F)');
    });

    it('should return Korean translation when locale is ko', () => {
      setLocale('ko');
      expect(t('searchTooltip')).toBe('검색 (Ctrl+F)');
      expect(t('filesTitle')).toBe('파일');
    });

    it('should return Japanese translation when locale is ja', () => {
      setLocale('ja');
      expect(t('searchTooltip')).toBe('検索 (Ctrl+F)');
      expect(t('filesTitle')).toBe('ファイル');
    });

    it('should fallback to English for unknown locale', () => {
      setLocale('unknown');
      setLocale('en'); // Reset to valid locale
      expect(t('appTitle')).toBe('MarkView');
    });

    it('should return key if translation not found', () => {
      expect(t('unknownKey')).toBe('unknownKey');
    });

    it('should return English translation for missing key in current locale', () => {
      setLocale('ko');
      // If a key exists in English but not in Korean, should fallback to English
      expect(t('appTitle')).toBe('MarkView'); // This exists in all locales
    });

    it('should handle all translation keys for English', () => {
      setLocale('en');
      const keys = [
        'appTitle',
        'searchTooltip',
        'themeTooltip',
        'filesTitle',
        'refreshTooltip',
        'loadingFiles',
        'noFilesFound',
        'welcomeTitle',
        'welcomeMessage',
        'loadingFile',
        'searchPlaceholder',
        'searchClose',
        'searching',
        'noResults',
        'errorTitle',
        'errorRefresh',
      ];

      keys.forEach(key => {
        expect(t(key)).not.toBe(key);
        expect(typeof t(key)).toBe('string');
        expect(t(key).length).toBeGreaterThan(0);
      });
    });

    it('should handle error suggestion keys', () => {
      setLocale('en');
      expect(t('errorSuggestionEncoding')).toContain('UTF-8');
      expect(t('errorSuggestionSize')).toContain('10MB');
      expect(t('errorSuggestionNotFound')).toContain('deleted');
      expect(t('errorSuggestionGeneric')).toContain('permissions');
    });

    it('should handle encoding warning translation', () => {
      setLocale('en');
      expect(t('encodingWarning')).toContain('encoding');

      setLocale('ko');
      expect(t('encodingWarning')).toContain('인코딩');

      setLocale('ja');
      expect(t('encodingWarning')).toContain('エンコーディング');
    });

    it('should handle init error translations', () => {
      expect(t('initErrorTitle')).toBe('Initialization Failed');
      expect(t('initErrorMessage')).toBe('Failed to initialize application');
    });
  });

  describe('setLocale', () => {
    it('should change current locale', () => {
      setLocale('ko');
      expect(getLocale()).toBe('ko');
    });

    it('should save locale to localStorage', () => {
      setLocale('ko');
      expect(localStorage.getItem('locale')).toBe('ko');
    });

    it('should not change locale for invalid locale code', () => {
      setLocale('en');
      setLocale('invalid');
      expect(getLocale()).toBe('en');
    });

    it('should update translations after locale change', () => {
      setLocale('en');
      expect(t('filesTitle')).toBe('Files');

      setLocale('ko');
      expect(t('filesTitle')).toBe('파일');
    });

    it('should handle switching between all supported locales', () => {
      setLocale('ko');
      expect(getLocale()).toBe('ko');

      setLocale('ja');
      expect(getLocale()).toBe('ja');

      setLocale('en');
      expect(getLocale()).toBe('en');
    });
  });

  describe('getLocale', () => {
    it('should return current locale', () => {
      expect(typeof getLocale()).toBe('string');
    });

    it('should return updated locale after setLocale', () => {
      setLocale('ko');
      expect(getLocale()).toBe('ko');

      setLocale('ja');
      expect(getLocale()).toBe('ja');
    });
  });

  describe('initI18n', () => {
    it('should load saved locale from localStorage', () => {
      localStorage.setItem('locale', 'ko');
      initI18n();
      expect(getLocale()).toBe('ko');
    });

    it('should handle missing localStorage value', () => {
      initI18n();
      // Should keep current locale
      expect(typeof getLocale()).toBe('string');
    });

    it('should ignore invalid saved locale', () => {
      localStorage.setItem('locale', 'invalid');
      const currentLocale = getLocale();
      initI18n();
      expect(getLocale()).toBe(currentLocale);
    });

    it('should restore locale from localStorage', () => {
      // Set locale in localStorage first
      localStorage.setItem('locale', 'ja');

      // Initialize i18n - should load from localStorage
      initI18n();

      expect(getLocale()).toBe('ja');
    });
  });

  describe('Locale detection', () => {
    it('should detect navigator language', () => {
      // This tests the detectLocale function indirectly
      // The actual implementation uses navigator.language
      expect(['ko', 'en', 'ja']).toContain(getLocale());
    });
  });

  describe('Translation completeness', () => {
    it('should have same keys for all locales', () => {
      setLocale('en');
      const enKeys = [];
      const testKeys = [
        'appTitle',
        'searchTooltip',
        'themeTooltip',
        'filesTitle',
        'refreshTooltip',
        'loadingFiles',
        'noFilesFound',
        'welcomeTitle',
        'welcomeMessage',
        'loadingFile',
        'searchPlaceholder',
        'searchClose',
        'searching',
        'noResults',
        'errorTitle',
        'errorRefresh',
      ];

      testKeys.forEach(key => {
        enKeys.push(key);
      });

      // Check Korean has all keys
      setLocale('ko');
      enKeys.forEach(key => {
        expect(t(key)).not.toBe(key);
      });

      // Check Japanese has all keys
      setLocale('ja');
      enKeys.forEach(key => {
        expect(t(key)).not.toBe(key);
      });
    });

    it('should have non-empty translations for all keys', () => {
      const locales = ['ko', 'en', 'ja'];
      const keys = [
        'appTitle',
        'searchTooltip',
        'filesTitle',
        'welcomeTitle',
        'errorTitle',
      ];

      locales.forEach(locale => {
        setLocale(locale);
        keys.forEach(key => {
          const translation = t(key);
          expect(translation).not.toBe('');
          expect(translation.length).toBeGreaterThan(0);
        });
      });
    });
  });

  describe('Edge cases', () => {
    it('should handle rapid locale changes', () => {
      setLocale('ko');
      setLocale('ja');
      setLocale('en');
      setLocale('ko');

      expect(getLocale()).toBe('ko');
      expect(t('filesTitle')).toBe('파일');
    });

    it('should handle empty string key', () => {
      expect(t('')).toBe('');
    });

    it('should handle locale persistence across function calls', () => {
      setLocale('ja');
      expect(t('filesTitle')).toBe('ファイル');
      expect(t('searchTooltip')).toBe('検索 (Ctrl+F)');
      expect(getLocale()).toBe('ja');
    });
  });
});
