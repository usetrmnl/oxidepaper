/** Every IANA timezone the browser knows, with UTC and the current one always offered. */
export const timezones = (current: string) => [...new Set(['UTC', current, ...Intl.supportedValuesOf('timeZone')])];

/** The browser's own timezone, which is usually where the devices hang. */
export const browserTimezone = () => Intl.DateTimeFormat().resolvedOptions().timeZone;
