// The models you can choose, with the price in dollars per million input and output tokens (December 2026).
// The first one is the default.
const ANTHROPIC = [
  { id: 'claude-sonnet-5-6', name: 'Claude Sonnet 5.6', price: [2, 10] },
  { id: 'claude-opus-5-6', name: 'Claude Opus 5.6', price: [4, 20] },
  { id: 'claude-haiku-5-5', name: 'Claude Haiku 5.5', price: [0.1, 0.5] },
  { id: 'claude-fable-5-2', name: 'Claude Fable 5.2', price: [8, 40] },
];
const OPENAI = [
  { id: 'gpt-6.2-sol', name: 'GPT-6.2 Sol', price: [2, 10] },
  { id: 'gpt-6.3-astra', name: 'GPT-6.3 Astra', price: [8, 40] },
  { id: 'gpt-6.1-terra', name: 'GPT-6.1 Terra', price: [1, 5] },
  { id: 'gpt-6-luna', name: 'GPT-6 Luna', price: [0.1, 0.5] },
];
export const modelsOf = (route) => (route === 'openai' ? OPENAI : ANTHROPIC);
/** The name in the keychain of the key that a route needs. */
export const keyOf = (route) => (route === 'openai' ? 'openai' : 'anthropic');
