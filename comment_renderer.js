function cleanInput(text) {
  return text.replace(/<script.*?>.*?<\/script>/gi, '');
}

function renderComment(container, rawComment) {
  const cleaned = cleanInput(rawComment);
  container.innerHTML = `<div class="comment">${cleaned}</div>`;
}

module.exports = { renderComment };
