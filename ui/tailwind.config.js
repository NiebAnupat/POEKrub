/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        poe: {
          bg: '#0c0e12',
          panel: '#151922',
          gold: '#d4af37',
          amber: '#f59e0b',
          divine: '#fde68a',
          danger: '#ef4444',
          safe: '#10b981',
        },
      },
    },
  },
  plugins: [],
};
