-- Lot 6 : pointage sur place. Méthode retenue et position (si envoyée) à l'arrivée et au départ.
ALTER TABLE attendance
    ADD COLUMN method_in    TEXT CHECK (method_in IN ('reseau', 'position', 'libre')),
    ADD COLUMN method_out   TEXT CHECK (method_out IN ('reseau', 'position', 'libre')),
    ADD COLUMN lat_in       DOUBLE PRECISION,
    ADD COLUMN lon_in       DOUBLE PRECISION,
    ADD COLUMN accuracy_in  DOUBLE PRECISION,
    ADD COLUMN distance_in  DOUBLE PRECISION,
    ADD COLUMN lat_out      DOUBLE PRECISION,
    ADD COLUMN lon_out      DOUBLE PRECISION,
    ADD COLUMN accuracy_out DOUBLE PRECISION,
    ADD COLUMN distance_out DOUBLE PRECISION;
