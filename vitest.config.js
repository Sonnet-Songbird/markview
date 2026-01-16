import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./src-ui/js/__tests__/setup.js'],
    coverage: {
      provider: 'v8',
      reporter: ['text', 'html', 'lcov'],
      include: ['src-ui/js/**/*.js'],
      exclude: [
        '**/__tests__/**',
        '**/node_modules/**',
        'src-ui/libs/**',
        'src-ui/js/main.js'
      ],
      all: true,
      lines: 70,
      functions: 70,
      branches: 70,
      statements: 70
    }
  }
})
