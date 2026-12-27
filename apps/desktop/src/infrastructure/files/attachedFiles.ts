import type { AttachedFiles } from "@/application/ports/attachedFiles";
import type { NewAttachment } from "@/domain/agentSession/attachment";
import { readAsDataUrl } from "@/infrastructure/files/readAsDataUrl";

const IMAGES = ["image/png", "image/jpeg", "image/gif", "image/webp"];
const MEGABYTE = 1024 * 1024;
const MAX_IMAGE_BYTES = 10 * MEGABYTE;
const MAX_TEXT_BYTES = MEGABYTE;
/** What the models take of each picture, before base 64. The server refuses more. */
const SENT_IMAGE_BYTES = 3_750_000;
/** They see nothing more in a larger one. */
const SENT_IMAGE_SIDE = 2_000;

async function drawn(picture: ImageBitmap, type: string, scale: number): Promise<Blob | null> {
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(picture.width * scale));
  canvas.height = Math.max(1, Math.round(picture.height * scale));
  canvas.getContext("2d")?.drawImage(picture, 0, 0, canvas.width, canvas.height);
  return new Promise((resolve) => canvas.toBlob(resolve, type, 0.85));
}

/** The picture as it goes: the same one when it already fits. */
async function fitting(file: File): Promise<Blob | null> {
  const picture = await createImageBitmap(file);
  try {
    const scale = Math.min(1, SENT_IMAGE_SIDE / Math.max(picture.width, picture.height));
    if (scale === 1 && file.size <= SENT_IMAGE_BYTES) {
      return file;
    }
    // Letters of a screen stay sharp in PNG, and a photo is much smaller in JPEG.
    for (const type of ["image/png", "image/jpeg"]) {
      const own = await drawn(picture, type, scale);
      if (own && own.size <= SENT_IMAGE_BYTES) {
        return own;
      }
    }
    return null;
  } finally {
    picture.close();
  }
}

async function readImage(file: File): Promise<NewAttachment | null> {
  if (file.size > MAX_IMAGE_BYTES) {
    return null;
  }
  const own = await fitting(file);
  return own && { type: "image", name: file.name, data: await readAsDataUrl(own) };
}

async function readText(file: File): Promise<NewAttachment | null> {
  if (file.size > MAX_TEXT_BYTES) {
    return null;
  }
  const text = new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer());
  return text.includes("\0") ? null : { type: "text", name: file.name, terminal: false, text };
}

/** What the largest icon of the app has, on a screen with twice the points. */
const ICON_SIDE = 144;

/** The middle of a picture. */
async function readIcon(file: File): Promise<string | null> {
  if (!IMAGES.includes(file.type) || file.size > MAX_IMAGE_BYTES) {
    return null;
  }
  const picture = await createImageBitmap(file);
  try {
    const side = Math.min(picture.width, picture.height);
    const canvas = document.createElement("canvas");
    canvas.width = ICON_SIDE;
    canvas.height = ICON_SIDE;
    canvas
      .getContext("2d")
      ?.drawImage(
        picture,
        (picture.width - side) / 2,
        (picture.height - side) / 2,
        side,
        side,
        0,
        0,
        ICON_SIDE,
        ICON_SIDE,
      );
    const own = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, "image/webp", 0.9),
    );
    return own && (await readAsDataUrl(own));
  } finally {
    picture.close();
  }
}

export function createAttachedFiles(): AttachedFiles {
  return {
    // A broken picture, a folder, or bytes that are not text.
    read: (file) =>
      (IMAGES.includes(file.type) ? readImage(file) : readText(file)).catch(() => null),
    readIcon: (file) => readIcon(file).catch(() => null),
  };
}
