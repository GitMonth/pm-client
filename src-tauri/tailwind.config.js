/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./frontend/index.html",
    "./frontend/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#eef4fb',
          100: '#d4e4f5',
          200: '#a9c9eb',
          300: '#7eade1',
          400: '#5392d7',
          500: '#2E75B6',
          600: '#255e91',
          700: '#1c476d',
          800: '#123048',
          900: '#091924',
        },
        accent: {
          50: '#fef3eb',
          100: '#fde0c7',
          200: '#fbc19f',
          300: '#f9a176',
          400: '#f7824e',
          500: '#ED7D31',
          600: '#be6427',
          700: '#8e4c1d',
          800: '#5f3314',
          900: '#2f1a0a',
        },
      },
      fontFamily: {
        sans: ['-apple-system', 'BlinkMacSystemFont', '"Segoe UI"', 'Roboto', '"Helvetica Neue"', 'Arial', '"Noto Sans"', 'sans-serif'],
      },
      spacing: {
        '18': '4.5rem',
      },
    },
  },
  plugins: [],
}