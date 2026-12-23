export const QUESTIONS = ['warning', 'file', 'system', 'missed', 'cannot', 'backup', 'password'] as const;

export type Question = (typeof QUESTIONS)[number];

/** The id belongs to the answer, because a browser opens a closed question when a link leads inside of it. */
export const answerId = (question: Question) => `answer-${question}`;
