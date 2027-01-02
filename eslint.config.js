// Rules that find real mistakes. The layout of the code is the work of Prettier.
import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import { UNCHECKED } from './unchecked.js';

export default [
  { ignores: UNCHECKED },
  js.configs.recommended,
  ...svelte.configs.recommended,
  { linterOptions: { reportUnusedDisableDirectives: 'error' }, languageOptions: { globals: globals.browser } },
  {
    rules: {
      'array-callback-return': 'error',
      'no-constructor-return': 'error',
      'no-self-compare': 'error',
      'no-unmodified-loop-condition': 'error',
      'no-unreachable-loop': 'error',
      // `const { a, ...rest } = x` is how the code leaves something out. A name such as _ says that it is not used.
      'no-unused-vars': ['error', { ignoreRestSiblings: true, argsIgnorePattern: '^_', varsIgnorePattern: '^_' }],
      // mask.js marks places in the text with control characters, on purpose.
      'no-control-regex': 'off',
      // These ask for another style, or for something that only matters in some places.
      'svelte/require-each-key': 'off',
      'svelte/prefer-svelte-reactivity': 'off',
      'svelte/no-useless-mustaches': 'off',
      // svelte-check sees the warnings of the compiler; this rule does not know all of them.
      'svelte/no-unused-svelte-ignore': 'off',
    },
  },
  // ESLint does not see that the first <script> of a component and the second one share a variable.
  { files: ['**/*.svelte'], rules: { 'no-useless-assignment': 'off' } },
];
