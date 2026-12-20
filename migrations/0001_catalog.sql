CREATE TABLE products (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL CHECK(length(trim(title)) BETWEEN 1 AND 120),
    description TEXT NOT NULL CHECK(length(description) <= 2000),
    price_cents INTEGER NOT NULL CHECK(price_cents BETWEEN 0 AND 99999999),
    category TEXT NOT NULL CHECK(length(trim(category)) BETWEEN 1 AND 60),
    thumbnail TEXT NOT NULL DEFAULT '',
    rating REAL NOT NULL CHECK(rating BETWEEN 0 AND 5)
);
CREATE INDEX products_category ON products(category);
-- One local demo workspace. No account identity is implied by this table.
CREATE TABLE favorites (
    product_id INTEGER PRIMARY KEY REFERENCES products(id) ON DELETE CASCADE
);
INSERT INTO products(title, description, price_cents, category, rating) VALUES
('Travel Backpack', 'Mochila para escapadas y días de trabajo.', 5900, 'accessories', 4.6),
('Desk Lamp', 'Lámpara de lectura con luz cálida.', 3900, 'home', 4.4),
('Thermal Bottle', 'Botella reutilizable de acero, 750 ml.', 3200, 'accessories', 4.5),
('Idea Notebook', 'Cuaderno para dibujar tu próxima idea.', 1200, 'stationery', 4.7),
('Studio Headphones', 'Audífonos para disfrutar cada detalle.', 8900, 'electronics', 4.3),
('Minimal Watch', 'Reloj sencillo para todos los días.', 7500, 'accessories', 4.2),
('Weekend Bag', 'Bolso ligero para un fin de semana.', 6500, 'accessories', 4.5),
('Reading Chair', 'Un lugar tranquilo para leer.', 19900, 'home', 4.8),
('Ceramic Mug', 'Taza de cerámica para tu café.', 1800, 'home', 4.6),
('Compact Keyboard', 'Teclado compacto para tu escritorio.', 6900, 'electronics', 4.4),
('Cable Organizer', 'Organiza los cables del escritorio.', 1500, 'accessories', 4.2),
('Laptop Stand', 'Soporte de aluminio para portátil.', 4500, 'electronics', 4.5),
('Phone Case', 'Funda ligera para teléfono.', 2200, 'accessories', 4.1),
('Side Table', 'Mesa auxiliar para espacios pequeños.', 7900, 'home', 4.3),
('Pocket Camera', 'Cámara de bolsillo de demostración.', 24900, 'electronics', 4.7),
('Phone Stand', 'Soporte de teléfono para videollamadas.', 1900, 'electronics', 4.6);
