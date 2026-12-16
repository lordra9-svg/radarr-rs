ALTER TABLE movies ADD COLUMN imdb_id TEXT;
ALTER TABLE movies ADD COLUMN root_folder_path TEXT;
ALTER TABLE movies ADD COLUMN release_date TEXT;

UPDATE movies SET minimum_availability = 'released' WHERE minimum_availability = 'preDB';
