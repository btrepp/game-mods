// Puts each line of a code block in an element, and each word of a command, for modset.css.
"use strict";
for (const code of document.querySelectorAll("pre > code")) {
  // Colours are elements already. None goes over the end of a line.
  const plain = code.childElementCount === 0;
  const lines = code.innerHTML.replace(/\n$/, "").split("\n").map(html => {
    const line = document.createElement("span");
    line.className = "line";
    line.innerHTML = html || "\n";
    if (plain && html) line.innerHTML = html.replace(/\S+/g, '<span class="word">$&</span>');
    return line;
  });
  code.replaceChildren(...lines);
}
