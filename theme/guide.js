// Copyright 2026 Mounir R'Quiba
// SPDX-License-Identifier: Apache-2.0

// What a page can do and HTML cannot: change the colours, copy an example, search. Without this
// file, or without a script at all, every page still reads and the menu still works.

'use strict';

const THEME_KEY = 'theme';
const MAXIMUM_RESULTS = 12;
/** The characters shown around the first word found. */
const EXCERPT_LENGTH = 150;
const EXCERPT_LEAD = 50;
const COPIED_MESSAGE_MS = 1500;

function currentTheme() {
  const chosen = document.documentElement.dataset.theme;
  if (chosen) {
    return chosen;
  }
  return matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
}

function setUpThemeSwitch() {
  const button = document.querySelector('[data-theme-switch]');
  button.hidden = false;
  button.addEventListener('click', () => {
    const next = currentTheme() === 'light' ? 'dark' : 'light';
    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem(THEME_KEY, next);
    } catch {
      // No storage: the choice lasts as long as the page.
    }
  });
}

function setUpCopyButtons() {
  if (!navigator.clipboard) {
    return;
  }
  for (const block of document.querySelectorAll('article pre')) {
    const frame = document.createElement('div');
    frame.className = 'code';
    block.replaceWith(frame);
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'copy-button';
    button.textContent = 'Copy';
    button.addEventListener('click', async () => {
      await navigator.clipboard.writeText(block.textContent);
      button.textContent = 'Copied';
      setTimeout(() => (button.textContent = 'Copy'), COPIED_MESSAGE_MS);
    });
    frame.append(block, button);
  }
}

/** The menu is longer than most screens: the reader sees where they are in it. */
function showPlaceInMenu() {
  const menu = document.getElementById('menu');
  const current = menu.querySelector('[aria-current]');
  if (current) {
    menu.scrollTop = Math.max(0, current.offsetTop - menu.clientHeight / 2);
  }
}

function loadScript(address) {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = address;
    script.onload = resolve;
    script.onerror = () => reject(new Error(`${address} did not load`));
    document.head.append(script);
  });
}

/** The index is large, and most readers never search: it is loaded at the first search. */
async function loadIndex(dialog) {
  window.search = {};
  await loadScript(dialog.dataset.searchLibrary);
  await loadScript(dialog.dataset.searchIndex);
  return {
    addresses: window.search.doc_urls,
    options: window.search.search_options,
    index: window.elasticlunr.Index.load(window.search.index),
  };
}

function excerptOf(body, words) {
  const text = body.toLowerCase();
  const positions = words.map((word) => text.indexOf(word)).filter((position) => position >= 0);
  const first = positions.length > 0 ? Math.min(...positions) : 0;
  // From the start of a word.
  const start = first > EXCERPT_LEAD ? body.indexOf(' ', first - EXCERPT_LEAD) + 1 : 0;
  const excerpt = body.slice(start, start + EXCERPT_LENGTH);
  return `${start > 0 ? '…' : ''}${excerpt}${start + EXCERPT_LENGTH < body.length ? '…' : ''}`;
}

function resultItem(address, found, words) {
  const item = document.createElement('li');
  const link = document.createElement('a');
  link.href = address;
  const title = document.createElement('strong');
  title.textContent = found.title;
  const place = document.createElement('small');
  place.textContent = address.replace(/#.*/, '');
  const excerpt = document.createElement('p');
  excerpt.textContent = excerptOf(found.body, words);
  link.append(title, place, excerpt);
  item.append(link);
  return item;
}

function setUpSearch() {
  const dialog = document.querySelector('[data-search]');
  const openButton = document.querySelector('[data-search-open]');
  const input = dialog.querySelector('input');
  const state = dialog.querySelector('[data-search-state]');
  const list = dialog.querySelector('[data-search-results]');
  let loading = null;

  async function showResults() {
    const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    if (words.length === 0) {
      list.replaceChildren();
      state.textContent = 'Type a word: a function, an error, a BIP.';
      return;
    }
    const { addresses, options, index } = await loading;
    const found = index.search(words.join(' '), options).slice(0, MAXIMUM_RESULTS);
    const items = found.map(({ ref }) =>
      resultItem(addresses[ref], index.documentStore.getDoc(ref), words),
    );
    list.replaceChildren(...items);
    state.textContent = items.length === 0 ? 'Nothing found.' : `${items.length} found.`;
  }

  function reportFailure(error) {
    state.textContent = `The search does not work: ${error.message}.`;
  }

  function open() {
    loading ??= loadIndex(dialog);
    dialog.showModal();
    input.select();
    showResults().catch(reportFailure);
  }

  openButton.hidden = false;
  openButton.addEventListener('click', open);
  input.addEventListener('input', () => showResults().catch(reportFailure));
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      list.querySelector('a')?.click();
    }
  });
  // A click beside the dialog, or on a result of the same page, closes it.
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog || event.target.closest('a')) {
      dialog.close();
    }
  });
  document.addEventListener('keydown', (event) => {
    const isWriting = event.target.closest?.('input, textarea');
    if (event.key === '/' && !isWriting && !event.metaKey && !event.ctrlKey) {
      event.preventDefault();
      open();
    }
  });
}

setUpThemeSwitch();
setUpCopyButtons();
showPlaceInMenu();
setUpSearch();
