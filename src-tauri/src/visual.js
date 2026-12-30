// Runs in the window of the visual editor, on the page of the wiki. Opens the visual editor of the wiki itself with the text from the app.
// Nothing is published from here: every way to publish gives the text back to the app instead.
// `visual.rs` asks for `window.wikimanitas.state`: loading, ready, done (with the text), closed or missing.
(async ({ text, label }) => {
  if (window.wikimanitas) return;
  const me = (window.wikimanitas = { state: 'loading', text: null });
  me.close = () => {
    if (me.state !== 'ready') return false;
    // Asks first if there are changes. Rejected: you stay.
    try { ve.init.target.tryTeardown().then(null, () => {}); } catch { return false; }
    return true;
  };
  try {
    const known = (m) => window.mw?.loader?.getState?.(m) ?? null;
    // `mw.loader` itself comes a moment after the page.
    for (let i = 0; i < 50 && !window.mw?.loader?.using; i++) await new Promise((r) => setTimeout(r, 100));
    const TARGET = 'ext.visualEditor.desktopArticleTarget', conf = window.mw?.config.get('wgVisualEditorConfig');
    // The wiki decides for which pages it has a visual editor: not for talk pages and templates, for instance.
    const fits = conf?.namespaces.includes(mw.config.get('wgNamespaceNumber')) && mw.config.get('wgPageContentModel') in conf.contentModels;
    if (!fits || !known(`${TARGET}.init`)) { me.state = 'missing'; return; }
    await mw.loader.using(['mediawiki.util', 'mediawiki.user', 'user.options', `${TARGET}.init`, 'ext.visualEditor.targetLoader']);
    // The parts of the page that lead elsewhere only take room here.
    mw.util.addCSS('#siteNotice, .vector-header-container, .vector-sticky-header-container, .vector-page-toolbar, .vector-column-start, .vector-column-end { display: none !important; }');
    mw.user.options.set({ useeditwarning: 1, 'visualeditor-hidevisualswitchpopup': 1 });
    const { targetLoader: loader } = mw.libs.ve;
    mw.libs.ve.disableWelcomeDialog?.();
    mw.libs.ve.disableEducationPopups?.();
    const request = loader.requestPageData;
    loader.requestPageData = function (mode, page, options = {}) {
      const p = request.call(this, 'visual', page, { ...options, sessionStore: false, section: null, wikitext: text, modified: true });
      return p.then((r) => {
        const v = r.visualeditor;
        // Whether you may edit the page only matters when the app publishes, with your account.
        if (v) Object.assign(v, { canEdit: true, blockinfo: null, notices: {} });
        return r;
      }).promise({ abort: p.abort });
    };
    await mw.loader.using(TARGET);
    let busy = false;
    const finish = function () {
      if (busy || me.state !== 'ready') return;
      if (!this.isSaveable()) { me.state = 'closed'; return; }
      busy = true;
      this.serialize(this.getDocToSave()).then((r) => {
        busy = false;
        if (typeof r?.content === 'string') Object.assign(me, { state: 'done', text: r.content });
      }, () => { busy = false; });
    };
    Object.assign(ve.init.mw.DesktopArticleTarget.prototype, {
      getSaveButtonLabel: () => label,
      // Its other actions are a review and a preview, which the app has itself.
      showSaveDialog(action) { if (!action || action === 'save') finish.call(this); },
      switchToWikitextEditor: finish,
      startSave: finish,
      save: finish,
    });
    mw.hook('ve.activationComplete').add(() => {
      const { target } = ve.init;
      // It had to know that this is not the text of the wiki. From here on only your own changes count.
      target.fromEditedState = false;
      target.updateToolbarSaveButtonState();
      me.state = 'ready';
    });
    mw.hook('ve.deactivationComplete').add(() => { if (me.state !== 'done') me.state = 'closed'; });
    mw.libs.ve.activateVe('visual');
  } catch (e) {
    console.error(e);
    me.state = 'missing';
  }
})
