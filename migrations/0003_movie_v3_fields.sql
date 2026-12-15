ALTER TABLE movies ADD COLUMN imdb_id TEXT;
ALTER TABLE movies ADD COLUMN root_folder_path TEXT;

UPDATE movies SET minimum_availability = 'released' WHERE minimum_availability = 'preDB';
