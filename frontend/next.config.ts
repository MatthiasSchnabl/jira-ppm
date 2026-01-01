import type { NextConfig } from "next";
import path from "path";

const nextConfig: NextConfig = {
  // React Strict Mode für bessere Entwicklungserfahrung
  reactStrictMode: true,
  
  // TypeScript wird während des Builds überprüft
  typescript: {
    ignoreBuildErrors: false,
  },
  
  // Turbopack-Konfiguration: Setze Root-Verzeichnis auf Frontend-Verzeichnis
  // um Warnung über multiple lockfiles zu vermeiden
  turbopack: {
    root: path.join(__dirname),
  },
};

export default nextConfig;
