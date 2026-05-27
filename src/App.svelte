<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { Editor, rootCtx, defaultValueCtx } from '@milkdown/core';
  import { commonmark } from '@milkdown/preset-commonmark';
  import { getMarkdown, replaceAll } from '@milkdown/utils';

  const EMPTY_CONTENT = '';

  const langs = {
    zh: {
      titlePlaceholder: '输入文件标题',
      selected: '已选择',
      selectFolder: '选择文件夹',
      saveTo: '保存至:',
      contentLabel: '正文内容',
      placeholder: '在此输入 Markdown 内容... 支持标题、粗体、链接、代码块等格式，按 Ctrl+Enter 快速创建',
      createBtn: '创建 .md 文件',
      creating: '创建中...',
      errTitle: '请输入标题',
      errFolder: '请选择保存文件夹',
      errEditor: '编辑器未就绪',
      errContent: '无法获取内容',
      errInit: '编辑器初始化失败',
      errFolderSelect: '文件夹选择失败',
      okCreated: '文件已创建',
    },
    en: {
      titlePlaceholder: 'Enter file title',
      selected: 'Selected',
      selectFolder: 'Select Folder',
      saveTo: 'Save to:',
      contentLabel: 'Content',
      placeholder: 'Enter Markdown here... Supports headings, bold, links, code blocks. Press Ctrl+Enter to create',
      createBtn: 'Create .md File',
      creating: 'Creating...',
      errTitle: 'Please enter a title',
      errFolder: 'Please select a folder',
      errEditor: 'Editor not ready',
      errContent: 'Unable to get content',
      errInit: 'Editor init failed',
      errFolderSelect: 'Folder selection failed',
      okCreated: 'File created',
    }
  };

  const rawLang = localStorage.getItem('md-maker-lang');
  let lang = (rawLang === 'zh' || rawLang === 'en') ? rawLang : 'zh';
  let t = langs[lang];

  function toggleLang() {
    lang = lang === 'zh' ? 'en' : 'zh';
    t = langs[lang];
    localStorage.setItem('md-maker-lang', lang);
    document.documentElement.lang = lang;
  }

  let editorContainer;
  let title = '';
  let selectedPath = '';
  let editorInstance;
  let status = 'ready';
  let editorReady = false;
  let creating = false;
  let proseMirrorEl;

  function checkContent() {
    if (!proseMirrorEl) return;
    const wrapper = editorContainer?.closest('.editor-wrapper');
    if (wrapper) {
      const text = proseMirrorEl.textContent?.trim() ?? '';
      wrapper.classList.toggle('has-content', text.length > 0);
    }
  }

  let statusTimer;
  function showStatus(msg, duration = 3000) {
    clearTimeout(statusTimer);
    status = msg;
    if (duration > 0) {
      statusTimer = setTimeout(() => { status = 'ready'; }, duration);
    }
  }

  onMount(() => {
    let unmounted = false;
    (async () => {
      try {
        editorInstance = Editor.make()
          .config((ctx) => {
            ctx.set(rootCtx, editorContainer);
            ctx.set(defaultValueCtx, EMPTY_CONTENT);
          })
          .use(commonmark);

        await editorInstance.create();
        if (unmounted) { editorInstance.destroy(); return; }
        editorReady = true;

        // Toggle placeholder visibility based on content
        proseMirrorEl = editorContainer.querySelector('.ProseMirror');
        if (proseMirrorEl) {
          proseMirrorEl.addEventListener('input', checkContent);
          checkContent();
        }
      } catch (e) {
        showStatus('error: ' + t.errInit, 0);
        console.error('Editor init error:', e);
      }
    })();

    function handleKeydown(e) {
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        createFile();
      }
    }
    document.addEventListener('keydown', handleKeydown);

    return () => {
      unmounted = true;
      clearTimeout(statusTimer);
      document.removeEventListener('keydown', handleKeydown);
      if (proseMirrorEl) {
        proseMirrorEl.removeEventListener('input', checkContent);
      }
      if (editorInstance) {
        editorInstance.destroy();
      }
    };
  });

  async function selectFolder() {
    try {
      const selected = await open({
        directory: true,
        multiple: false
      });
      if (selected) {
        selectedPath = selected;
      }
    } catch (e) {
      showStatus('error: ' + t.errFolderSelect, 0);
    }
  }

  function getMarkdownContent() {
    if (!editorInstance) return '';

    try {
      const content = editorInstance.action(getMarkdown());
      return content || '';
    } catch (e) {
      console.error('getMarkdown error:', e);
      return '';
    }
  }

  async function createFile() {
    if (creating) return;
    if (!title.trim()) {
      showStatus('error: ' + t.errTitle, 3000);
      return;
    }
    if (!selectedPath) {
      showStatus('error: ' + t.errFolder, 3000);
      return;
    }
    if (!editorReady || !editorInstance) {
      showStatus('error: ' + t.errEditor, 0);
      return;
    }
    creating = true;
    try {
      const content = getMarkdownContent();
      if (!content.trim()) {
        showStatus('error: ' + t.errContent, 3000);
        creating = false;
        return;
      }
      await invoke('create_markdown_file', {
        title: title.trim(),
        content,
        path: selectedPath
      });
      showStatus('success: ' + t.okCreated, 3000);
      title = '';
      editorInstance.action(replaceAll('\n'));
      setTimeout(checkContent, 50);
    } catch (e) {
      showStatus('error: ' + e, 5000);
    } finally {
      creating = false;
    }
  }
</script>

<main>
  <header>
    <h1>md-maker</h1>
    <button class="lang-btn" onclick={toggleLang}>{lang === 'zh' ? 'EN' : '中'}</button>
  </header>

  <div class="controls">
    <div class="input-row">
      <input
        type="text"
        bind:value={title}
        placeholder={t.titlePlaceholder}
      />
      <button onclick={selectFolder}>
        {selectedPath ? t.selected : t.selectFolder}
      </button>
    </div>
    {#if selectedPath}
      <div class="path-display" title={selectedPath}>{t.saveTo} {selectedPath}</div>
    {/if}
  </div>

  <div class="editor-section">
    <span class="editor-label">{t.contentLabel}</span>
    <div class="editor-wrapper" data-placeholder={t.placeholder}>
      <div bind:this={editorContainer}></div>
    </div>
  </div>

  <div class="footer">
    <button class="create-btn" onclick={createFile} disabled={creating}>
      {creating ? t.creating : t.createBtn}
    </button>
    {#if status !== 'ready'}
      <span class="status" class:error={status.startsWith('error')}>{status}</span>
    {/if}
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 16px;
    box-sizing: border-box;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 16px;
  }

  header h1 {
    margin: 0;
    font-size: 24px;
    color: #333;
  }

  .lang-btn {
    padding: 4px 12px;
    font-size: 13px;
    font-weight: 600;
    border: 1px solid #ccc;
    border-radius: 4px;
    background: #fff;
    color: #555;
    cursor: pointer;
    min-width: 36px;
  }

  .lang-btn:hover {
    background: #f0f0f0;
    border-color: #999;
  }

  .controls {
    margin-bottom: 16px;
  }

  .input-row {
    display: flex;
    gap: 8px;
  }

  input {
    flex: 1;
    padding: 10px 12px;
    font-size: 14px;
    border: 1px solid #ddd;
    border-radius: 6px;
    outline: none;
  }

  input:focus {
    border-color: #4a90d9;
  }

  button {
    padding: 10px 16px;
    font-size: 14px;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    background: #f0f0f0;
    color: #333;
  }

  button:hover {
    background: #e0e0e0;
  }

  .path-display {
    margin-top: 8px;
    font-size: 12px;
    color: #666;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  .editor-section {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .editor-label {
    font-size: 13px;
    color: #555;
    margin-bottom: 6px;
    font-weight: 500;
  }

  .editor-wrapper {
    flex: 1;
    overflow: auto;
    border: 2px solid #ddd;
    border-radius: 8px;
    position: relative;
    background: #fff;
    transition: border-color 0.2s;
  }

  .editor-wrapper::before {
    content: attr(data-placeholder);
    position: absolute;
    top: 12px;
    left: 12px;
    color: #bbb;
    font-size: 14px;
    pointer-events: none;
    z-index: 1;
  }

  .editor-wrapper:focus-within::before {
    display: none;
  }

  :global(.editor-wrapper.has-content)::before {
    display: none;
  }

  .editor-wrapper:focus-within {
    border-color: #4a90d9;
  }

  .editor-wrapper :global(.milkdown) {
    height: 100%;
  }

  .editor-wrapper :global(.ProseMirror) {
    min-height: 100%;
    padding: 12px;
    outline: none;
  }

  .footer {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-top: 16px;
  }

  .create-btn {
    padding: 12px 24px;
    font-size: 16px;
    background: #4a90d9;
    color: white;
  }

  .create-btn:hover {
    background: #3a7fc9;
  }

  .create-btn:disabled {
    background: #a0c4e8;
    cursor: not-allowed;
  }

  .status {
    font-size: 14px;
    color: #4a90d9;
  }

  .status.error {
    color: #e53935;
  }
</style>