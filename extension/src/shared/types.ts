// Types matching the ClueMind-Server JSON API response format.

export interface ServerDrop {
  id: string;
  content: ServerDropContent;
  metadata: ServerDropMetadata;
  createdAt: string;
  updatedAt: string;
  status: 'raw' | 'processed' | 'archived';
}

export type ServerDropContent =
  | { type: 'text'; text: string }
  | { type: 'url'; url: string; title?: string }
  | { type: 'image'; path: string; ocrText?: string }
  | { type: 'file'; path: string; fileType?: string }
  | { type: 'voice'; path: string; transcription?: string };

export interface ServerDropMetadata {
  source: string;
  tags: string[];
  relatedFrameworkIds: string[];
}

export interface ServerDropListResponse {
  items: ServerDrop[];
  total: number;
  limit: number;
  offset: number;
}
