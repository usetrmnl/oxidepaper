/** POSTs JSON to a web route, sending the CSRF token from the `XSRF-TOKEN` cookie as Inertia does. */
export async function postJson<T>(url: string, body: unknown, signal?: AbortSignal): Promise<T> {
    const token = document.cookie
        .split('; ')
        .find((cookie) => cookie.startsWith('XSRF-TOKEN='))
        ?.slice('XSRF-TOKEN='.length);

    return send<T>(url, {
        method: 'POST',
        signal,
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            ...(token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {}),
        },
        body: JSON.stringify(body),
    });
}

export async function getJson<T>(url: string, signal?: AbortSignal): Promise<T> {
    return send<T>(url, { signal, headers: { Accept: 'application/json' } });
}

async function send<T>(url: string, init: RequestInit): Promise<T> {
    const response = await fetch(url, init);
    const json = await response.json().catch(() => null);
    if (!response.ok) {
        const firstError = Object.values(json?.errors ?? {}).flat()[0];
        throw new Error(String(firstError ?? json?.message ?? `Request failed with ${response.status}`));
    }

    return json as T;
}
