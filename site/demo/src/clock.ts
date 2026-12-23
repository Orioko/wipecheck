const DAY_MS = 24 * 60 * 60 * 1000;
const twoDigits = (value: number) => String(value).padStart(2, '0');

/** Local time without a zone, as the program writes it. */
export const toLocalTime = (date: Date) =>
  [
    [date.getFullYear(), twoDigits(date.getMonth() + 1), twoDigits(date.getDate())].join('-'),
    [date.getHours(), date.getMinutes(), date.getSeconds()].map(twoDigits).join(':'),
  ].join('T');

export const yesterday = () => new Date(Date.now() - DAY_MS);
