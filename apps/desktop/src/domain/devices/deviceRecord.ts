export type DeviceRecord = {
  id: string;
  name: string;
  platform: string;
  createdAtUnixMs: number;
  lastSeenAtUnixMs: number | null;
  revokedAtUnixMs: number | null;
};
