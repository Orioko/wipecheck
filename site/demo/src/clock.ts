const DAY_MS = 24 * 60 * 60 * 1000;
const twoDigits = (value: number) => String(value).padStart(2, '0');

/** Local time without a zone, as the program writes it. */
export const toLocalTime = (date: Date) =>
  [
    [date.getFullYear(), twoDigits(date.getMonth() + 1), twoDigits(date.getDate())].join('-'),
    [date.getHours(), date.getMinutes(), date.getSeconds()].map(twoDigits).join(':'),
  ].join('T');

/** A folder with its time in the name. */
export const nameByTime = (prefix: string, localTime: string) => `${prefix}${localTime.replace(/[T:]/g, '-')}`;

export const yesterday = () => new Date(Date.now() - DAY_MS);
