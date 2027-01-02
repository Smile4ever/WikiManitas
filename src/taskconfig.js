// What the settings of a task mean.
/** Is there anything the task would do on a page? */
export const doesSomething = (config) =>
  !!config &&
  (config.rules.some((r) => r.on && (r.find || r.sub.length)) ||
    config.templates.length > 0 ||
    config.dead_links ||
    config.dead_links_plain ||
    config.dp ||
    (config.module_on && !!config.module.trim()) ||
    [
      config.fixes,
      config.category_added,
      config.category_removed,
      config.cat_replace,
      config.files,
      config.unlink,
    ].some((x) => x.some((y) => y.trim())) ||
    [config.prepend, config.append, config.typo_page, config.ai_instruction, config.program].some((x) => x.trim()));
