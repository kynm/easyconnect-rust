var __defProp = Object.defineProperty;
var __name = (target, value) => __defProp(target, "name", { value, configurable: true });

// worker.ts
var BLOCKED_PUBLIC_PREFIXES = ["/metrics", "/api/docs", "/api/openapi.json"];
var BACKEND_EXACT_PATHS = /* @__PURE__ */ new Set([
  "/up",
  "/manifest.webmanifest",
  "/robots.txt",
  "/sitemap.xml",
  "/llms.txt",
  "/llms-full.txt",
  "/app"
]);
var BACKEND_PREFIXES = ["/api/", "/health/", "/auth/"];
function isBlockedPublicPath(pathname) {
  return BLOCKED_PUBLIC_PREFIXES.some(
    (prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`)
  );
}
__name(isBlockedPublicPath, "isBlockedPublicPath");
function isBackendPath(pathname) {
  if (BACKEND_EXACT_PATHS.has(pathname)) {
    return true;
  }
  return BACKEND_PREFIXES.some((prefix) => pathname.startsWith(prefix));
}
__name(isBackendPath, "isBackendPath");
function buildProxyHeaders(request, publicUrl, env) {
  const headers = new Headers(request.headers);
  const clientIp = request.headers.get("CF-Connecting-IP");
  if (clientIp) {
    headers.set("X-Forwarded-For", clientIp);
  }
  headers.set("X-Forwarded-Proto", "https");
  headers.set("X-Forwarded-Host", publicUrl.host);
  if (env.CF_ACCESS_CLIENT_ID && env.CF_ACCESS_CLIENT_SECRET) {
    headers.set("CF-Access-Client-Id", env.CF_ACCESS_CLIENT_ID);
    headers.set("CF-Access-Client-Secret", env.CF_ACCESS_CLIENT_SECRET);
  }
  return headers;
}
__name(buildProxyHeaders, "buildProxyHeaders");
var worker_default = {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (isBlockedPublicPath(url.pathname)) {
      return new Response("Forbidden", {
        status: 403,
        headers: {
          "Content-Type": "text/plain; charset=utf-8",
          "Cache-Control": "no-store"
        }
      });
    }
    if (isBackendPath(url.pathname)) {
      const headers = buildProxyHeaders(request, url, env);
      const init = {
        method: request.method,
        headers,
        body: request.method === "GET" || request.method === "HEAD" ? void 0 : request.body,
        redirect: "manual"
      };
      let upstreamResponse;
      try {
        if (env.VPC_BACKEND) {
          upstreamResponse = await env.VPC_BACKEND.fetch(request.url, init);
        } else if (env.BACKEND_ORIGIN) {
          const targetUrl = new URL(url.pathname + url.search, env.BACKEND_ORIGIN);
          upstreamResponse = await fetch(targetUrl.toString(), init);
        } else {
          return Response.json(
            {
              status: "error",
              code: "BACKEND_NOT_CONFIGURED",
              message: "Staging backend origin ch\u01B0a \u0111\u01B0\u1EE3c c\u1EA5u h\xECnh."
            },
            { status: 503, headers: { "Cache-Control": "no-store" } }
          );
        }
      } catch {
        return Response.json(
          {
            status: "error",
            code: "BAD_GATEWAY",
            message: "Kh\xF4ng th\u1EC3 k\u1EBFt n\u1ED1i t\u1EDBi backend staging."
          },
          { status: 502, headers: { "Cache-Control": "no-store" } }
        );
      }
      const responseHeaders = new Headers(upstreamResponse.headers);
      responseHeaders.set("X-Robots-Tag", "noindex, nofollow, noarchive");
      if (url.pathname.startsWith("/api/") || url.pathname.startsWith("/auth/")) {
        responseHeaders.set("Cache-Control", "private, no-store");
      }
      return new Response(upstreamResponse.body, {
        status: upstreamResponse.status,
        statusText: upstreamResponse.statusText,
        headers: responseHeaders
      });
    }
    const assetResponse = await env.ASSETS.fetch(request);
    const assetHeaders = new Headers(assetResponse.headers);
    assetHeaders.set("X-Robots-Tag", "noindex, nofollow, noarchive");
    return new Response(assetResponse.body, {
      status: assetResponse.status,
      statusText: assetResponse.statusText,
      headers: assetHeaders
    });
  }
};
export {
  worker_default as default
};
//# sourceMappingURL=worker.js.map
