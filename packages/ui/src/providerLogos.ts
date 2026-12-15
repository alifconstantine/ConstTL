import geminiSvg from "./assets/providers/gemini.svg?raw";
import openaiSvg from "./assets/providers/openai.svg?raw";
import grokSvg from "./assets/providers/grok.svg?raw";
import deepgramSvg from "./assets/providers/deepgram.svg?raw";
import openrouterSvg from "./assets/providers/openrouter.svg?raw";
import elevenlabsSvg from "./assets/providers/elevenlabs.svg?raw";
import customSvg from "./assets/providers/custom.svg?raw";

/** Raw SVG markup sourced from https://thesvg.org/ (inline-rendered so currentColor adapts to Dark/Light). */
export const PROVIDER_SVG_MAP: Record<string, string> = {
  gemini: geminiSvg,
  openai: openaiSvg,
  grok: grokSvg,
  deepgram: deepgramSvg,
  openrouter: openrouterSvg,
  elevenlabs: elevenlabsSvg,
  custom: customSvg,
};

export function getProviderSvg(brandIcon: string): string {
  return PROVIDER_SVG_MAP[brandIcon] ?? customSvg;
}
