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
// Of the many at OpenRouter: those that can use tools and did best in tests, first the one that costs nothing.
// When a free model is too busy, the next free one gets the question: `FREE` in openrouter.rs has the same ones.
// Without ":free" GLM 5.3 is a paid model.
const OPENROUTER = [
  { id: 'z-ai/glm-5.3:free', name: 'GLM 5.3', price: [0, 0] },
  { id: '~recursive/flint-latest:free', name: 'Flint', price: [0, 0] },
  { id: 'particle-ai/particle-1:free', name: 'Particle-1', price: [0, 0] },
  { id: 'moonshotai/kimi-k3.2-flash', name: 'Kimi K3.2 Flash', price: [0.3, 1.2] },
  { id: 'deepseek/deepseek-v4.1-flash-1214', name: 'DeepSeek V4.1 Flash', price: [0.02, 0.1] },
  { id: 'anthropic/claude-sonnet-5.6', name: 'Claude Sonnet 5.6', price: [2, 10] },
  { id: 'anthropic/claude-opus-5.6', name: 'Claude Opus 5.6', price: [4, 20] },
];
// GitHub Copilot tells itself which others your subscription has.
const COPILOT = [{ id: 'auto', name: 'Auto', price: [0, 0] }];
const KNOWN = [...ANTHROPIC, ...OPENAI, ...OPENROUTER, ...COPILOT];
// Copilot and OpenRouter write the same model a little differently: claude-opus-5.6, anthropic/claude-opus-5.6.
const plain = (id) => id.replace(/^.*\//, '').replaceAll('.', '-');
/** The name of a model as people know it. One that is not in the lists keeps its own name. */
export const modelName = (id) =>
  (KNOWN.find((m) => m.id === id) ?? KNOWN.find((m) => plain(m.id) === plain(id)))?.name ?? id;
/** The names of the routes, as the core gives them with an answer. */
export const ROUTES = {
  claude_code: 'Claude Code',
  codex: 'Codex',
  copilot: 'GitHub Copilot',
  api: 'Anthropic API',
  openai: 'OpenAI API',
  openrouter: 'OpenRouter',
  ollama: 'Ollama',
};
/** Codex uses the same models as the API of OpenAI. Those of Ollama are the ones on that computer. */
const LISTS = { openai: OPENAI, codex: OPENAI, copilot: COPILOT, openrouter: OPENROUTER, ollama: [] };
export const modelsOf = (route) => LISTS[route] ?? ANTHROPIC;
/** Whose models and key a route uses; also the name of that key in the keychain. Ollama and Copilot have none. */
export const keyOf = (route) =>
  route === 'codex' ? 'openai' : ['openai', 'openrouter', 'ollama', 'copilot'].includes(route) ? route : 'anthropic';
/** Whether the user has to say what a model costs. OpenRouter and Copilot tell it with each answer, and Ollama is free. */
export const priced = (route) => !['openrouter', 'copilot', 'ollama', 'none'].includes(route);
