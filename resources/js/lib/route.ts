type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

type QueryParams = Record<string, string | number | boolean | null | undefined>;

export type RouteOptions = {
  query?: QueryParams;
};

export type RouteDefinition<TMethod extends Method> = {
  url: string;
  method: TMethod;
};

export type RouteFormDefinition<TMethod extends Method> = {
  action: string;
  method: TMethod;
};

export type Route<TMethod extends Method> = {
  (options?: RouteOptions): RouteDefinition<TMethod>;
  url: (options?: RouteOptions) => string;
  form: (options?: RouteOptions) => RouteFormDefinition<TMethod>;
  method: TMethod;
};

function withQuery(path: string, query?: QueryParams): string {
  if (!query) {
    return path;
  }

  const params = new URLSearchParams();

  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === null) {
      continue;
    }

    params.set(
      key,
      typeof value === 'boolean' ? (value ? '1' : '0') : String(value),
    );
  }

  const search = params.toString();

  return search ? `${path}?${search}` : path;
}

/**
 * Describe one of the server's routes so pages can link to it, visit it,
 * or submit a form to it without hard-coding its URL and method.
 */
export function route<TMethod extends Method>(
  method: TMethod,
  path: string,
): Route<TMethod> {
  const url = (options?: RouteOptions) => withQuery(path, options?.query);

  return Object.assign(
    (options?: RouteOptions) => ({ url: url(options), method }),
    {
      url,
      form: (options?: RouteOptions) => ({ action: url(options), method }),
      method,
    },
  );
}
