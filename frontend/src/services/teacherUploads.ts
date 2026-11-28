import { apiUpload } from './api'

export interface TeacherUpload { file: File; publicId?: string }

export async function uploadTeacherFiles(files: TeacherUpload[], category: string): Promise<string[]> {
  if (files.length > 50 || files.some(({ file }) => file.size === 0 || file.size > 50 * 1024 * 1024)) {
    throw new Error('Chọn tối đa 50 tệp, mỗi tệp lớn hơn 0 và không vượt 50 MiB.')
  }
  const ids: string[] = []
  for (const entry of files) {
    if (!entry.publicId) {
      const body = new FormData()
      body.append('file', entry.file)
      body.append('category', category)
      entry.publicId = (await apiUpload<{ public_id: string }>('/api/v1/files/upload', body)).public_id
    }
    ids.push(entry.publicId)
  }
  return ids
}
