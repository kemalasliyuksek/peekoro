import { defineConfig } from "astro/config";

export default defineConfig({
  // Needed for the links between the languages. Set it once there is a domain
  site: process.env.SITE_URL || undefined,
  i18n: { defaultLocale: "en", locales: ["en", "tr"] },
  devToolbar: { enabled: false },
});
