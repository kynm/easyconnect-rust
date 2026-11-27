interface FetcherBinding {
  fetch(input: RequestInfo | URL, init?: RequestInit): Promise<Response>;
}

export interface Env {
  ASSETS: FetcherBinding;
  VPC_BACKEND?: FetcherBinding;
  BACKEND_ORIGIN?: string;
  GATEWAY_SHARED_SECRET?: string;
  CF_ACCESS_CLIENT_ID?: string;
  CF_ACCESS_CLIENT_SECRET?: string;
  PUBLIC_ORIGIN?: string;
}

const BLOCKED_PUBLIC_PREFIXES = ['/metrics', '/api/docs', '/api/openapi.json'];

const BACKEND_EXACT_PATHS = new Set([
  '/up',
  '/manifest.webmanifest',
  '/robots.txt',
  '/sitemap.xml',
  '/llms.txt',
  '/llms-full.txt',
  '/app',
]);

const BACKEND_PREFIXES = ['/api/', '/health/', '/auth/'];

function isBlockedPublicPath(pathname: string): boolean {
  return BLOCKED_PUBLIC_PREFIXES.some(
    (prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`),
  );
}

function isBackendPath(pathname: string): boolean {
  if (BACKEND_EXACT_PATHS.has(pathname)) {
    return true;
  }
  return BACKEND_PREFIXES.some((prefix) => pathname.startsWith(prefix));
}

function buildProxyHeaders(request: Request, publicUrl: URL, env: Env): Headers {
  const headers = new Headers(request.headers);
  const clientIp = request.headers.get('CF-Connecting-IP');
  if (clientIp) {
    headers.set('X-Forwarded-For', clientIp);
  }
  headers.set('X-Forwarded-Proto', 'https');
  headers.set('X-Forwarded-Host', publicUrl.host);
  if (env.GATEWAY_SHARED_SECRET) {
    headers.set('X-Gateway-Secret', env.GATEWAY_SHARED_SECRET);
  }
  if (env.CF_ACCESS_CLIENT_ID && env.CF_ACCESS_CLIENT_SECRET) {
    headers.set('CF-Access-Client-Id', env.CF_ACCESS_CLIENT_ID);
    headers.set('CF-Access-Client-Secret', env.CF_ACCESS_CLIENT_SECRET);
  }
  return headers;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);

    if (isBlockedPublicPath(url.pathname)) {
      return new Response('Forbidden', {
        status: 403,
        headers: {
          'Content-Type': 'text/plain; charset=utf-8',
          'Cache-Control': 'no-store',
        },
      });
    }

    if (isBackendPath(url.pathname)) {
      const headers = buildProxyHeaders(request, url, env);
      const init: RequestInit = {
        method: request.method,
        headers,
        body: request.method === 'GET' || request.method === 'HEAD' ? undefined : request.body,
        redirect: 'manual',
      };

      let upstreamResponse: Response;
      try {
        if (env.VPC_BACKEND) {
          upstreamResponse = await env.VPC_BACKEND.fetch(request.url, init);
        } else if (env.BACKEND_ORIGIN) {
          const targetUrl = new URL(url.pathname + url.search, env.BACKEND_ORIGIN);
          upstreamResponse = await fetch(targetUrl.toString(), init);
        } else {
          return Response.json(
            {
              status: 'error',
              code: 'BACKEND_NOT_CONFIGURED',
              message: 'Staging backend origin chưa được cấu hình.',
            },
            { status: 503, headers: { 'Cache-Control': 'no-store' } },
          );
        }
      } catch {
        return Response.json(
          {
            status: 'error',
            code: 'BAD_GATEWAY',
            message: 'Không thể kết nối tới backend staging.',
          },
          { status: 502, headers: { 'Cache-Control': 'no-store' } },
        );
      }

      const responseHeaders = new Headers(upstreamResponse.headers);
      responseHeaders.set('X-Robots-Tag', 'noindex, nofollow, noarchive');
      if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/auth/')) {
        responseHeaders.set('Cache-Control', 'private, no-store');
      }

      return new Response(upstreamResponse.body, {
        status: upstreamResponse.status,
        statusText: upstreamResponse.statusText,
        headers: responseHeaders,
      });
    }

    const assetResponse = await env.ASSETS.fetch(request);
    const assetHeaders = new Headers(assetResponse.headers);
    assetHeaders.set('X-Robots-Tag', 'noindex, nofollow, noarchive');
    return new Response(assetResponse.body, {
      status: assetResponse.status,
      statusText: assetResponse.statusText,
      headers: assetHeaders,
    });
  },
};
