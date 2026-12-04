/* global document, Image -- run in the page */
/**
 * Handed to `page.evaluate`: pictures (data URLs) laid out in rows under a title, each with its label, as one PNG data URL.
 * `fit`: every picture this wide, whatever its own size.
 */
export async function composeSheet({ title, cells, columns, note, scale = 1, fit = 0 }) {
  const images = await Promise.all(
    cells.map(async (c) => {
      const i = new Image();
      i.src = c.url;
      await i.decode();
      return i;
    }),
  );
  // `fit`: every picture this wide, whatever its own size.
  const w = fit || images[0].width * scale;
  const h = fit ? (fit * images[0].height) / images[0].width : images[0].height * scale;
  const label = 26;
  const rows = Math.ceil(cells.length / columns);
  const canvas = document.createElement('canvas');
  const gap = 6;
  const head = 40 + (note ? 22 : 0);
  canvas.width = columns * (w + gap) + gap;
  canvas.height = head + rows * (h + label + gap) + gap;
  const g = canvas.getContext('2d');
  g.fillStyle = '#f5f1e6';
  g.fillRect(0, 0, canvas.width, canvas.height);
  g.fillStyle = '#2b2624';
  g.font = '600 20px system-ui';
  g.fillText(title, gap + 4, 28);
  g.font = '15px system-ui';
  if (note) g.fillText(note, gap + 4, 50);
  g.imageSmoothingEnabled = scale < 1 || fit > 0;
  g.imageSmoothingQuality = 'high';
  images.forEach((img, i) => {
    const x = gap + (i % columns) * (w + gap);
    const y = head + Math.floor(i / columns) * (h + label + gap);
    g.drawImage(img, x, y, w, h);
    g.font = '600 15px system-ui';
    g.fillText(cells[i].label, x + 4, y + h + 18);
  });
  return canvas.toDataURL('image/png');
}
