import type { APIRoute } from 'astro';
import { abs, href } from '../lib/site';

export const GET: APIRoute = () =>
  new Response(`User-agent: *\nDisallow: ${href('/demo/')}\n\nSitemap: ${abs('/sitemap.xml')}\n`, {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
