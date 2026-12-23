// Turns a picture (data URL) clockwise by drawing it on a canvas. CSS `transform` would keep the
// old width and height for the layout, so a picture on its side would be cut off.
export async function rotated(src: string, degrees = 0): Promise<string> {
  if (!degrees) return src;
  const img = new Image();
  img.src = src;
  await img.decode();
  const canvas = document.createElement("canvas");
  const sideways = degrees % 180 !== 0;
  canvas.width = sideways ? img.naturalHeight : img.naturalWidth;
  canvas.height = sideways ? img.naturalWidth : img.naturalHeight;
  const g = canvas.getContext("2d");
  if (!g) return src;
  g.translate(canvas.width / 2, canvas.height / 2);
  g.rotate((degrees * Math.PI) / 180);
  g.drawImage(img, -img.naturalWidth / 2, -img.naturalHeight / 2);
  return canvas.toDataURL("image/jpeg", 0.9);
}
