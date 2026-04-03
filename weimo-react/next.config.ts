import type { NextConfig } from "next";

const backendOrigin = (
  process.env.WEIMO_SERVER_URL ?? "http://127.0.0.1:8000"
).replace(/\/$/, "");

const nextConfig: NextConfig = {
  reactStrictMode: true,
  allowedDevOrigins: ["192.168.100.161"],
  async rewrites() {
    return [
      {
        source: "/favicon.ico",
        destination: "/icon",
      },
      {
        source: "/api/:path*",
        destination: `${backendOrigin}/:path*`,
      },
    ];
  },
};

export default nextConfig;
