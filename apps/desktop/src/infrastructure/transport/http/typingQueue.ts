/**
 * Sends what is typed in order, one request at a time. What is typed meanwhile goes together in
 * the next one: two requests at once could arrive swapped.
 */
export function createTypingQueue(send: (data: string) => Promise<void>) {
  let waiting = "";
  let sending: Promise<void> | null = null;

  const drain = async () => {
    try {
      while (waiting) {
        const data = waiting;
        waiting = "";
        await send(data);
      }
    } finally {
      waiting = "";
      sending = null;
    }
  };

  return (data: string): Promise<void> => {
    waiting += data;
    sending ??= drain();
    return sending;
  };
}
