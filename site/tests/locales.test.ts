import { describe, expect, it } from "vitest";
import en from "@/locales/en.json";
import fr from "@/locales/fr.json";

function textsOf(value: unknown, path = ""): [string, string][] {
  if (value && typeof value === "object") {
    return Object.entries(value).flatMap(([key, child]) =>
      textsOf(child, path ? `${path}.${key}` : key)
    );
  }
  return [[path, String(value)]];
}

function placeholdersOf(texts: [string, string][]) {
  return texts.map(([path, text]) => [path, text.match(/\{\w+\}/g)]);
}

describe("traductions", () => {
  const enTexts = textsOf(en);
  const frTexts = textsOf(fr);

  it("ont les mêmes clés et les mêmes variables en français et en anglais", () => {
    expect(placeholdersOf(frTexts)).toEqual(placeholdersOf(enTexts));
  });

  it("n'ont pas de guillemets typographiques", () => {
    expect([...enTexts, ...frTexts].filter(([, text]) => /[«»“”]/.test(text))).toEqual([]);
  });
});
