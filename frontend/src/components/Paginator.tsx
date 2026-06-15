import { useState, useEffect } from 'react';

interface PaginatorProps {
    totalRecords: number;
    rowsPerPage: number;
    rowsPerPageOptions?: number[];
    onPageChange: (startIndex: number, endIndex: number) => void;
}

export function Paginator({
    totalRecords,
    rowsPerPage: initialRowsPerPage,
    rowsPerPageOptions = [10, 20, 30],
    onPageChange
}: PaginatorProps) {
    const [currentPage, setCurrentPage] = useState(0);
    const [rowsPerPage, setRowsPerPage] = useState(initialRowsPerPage);

    const totalPages = Math.ceil(totalRecords / rowsPerPage);
    const startIndex = currentPage * rowsPerPage;
    const endIndex = Math.min(startIndex + rowsPerPage, totalRecords);

    useEffect(() => {
        onPageChange(startIndex, endIndex);
    }, [currentPage, rowsPerPage, startIndex, endIndex, onPageChange]);

    const updateUI = () => {
        // Update rowsPerPage when totalRecords changes
        if (currentPage >= totalPages) {
            setCurrentPage(Math.max(0, totalPages - 1));
        }
    };

    useEffect(() => {
        updateUI();
    }, [totalRecords, totalPages, currentPage]);

    const renderPageNumbers = () => {
        const maxVisible = 5;
        let startPage = Math.max(0, currentPage - Math.floor(maxVisible / 2));
        let endPage = Math.min(totalPages - 1, startPage + maxVisible - 1);

        if (endPage - startPage + 1 < maxVisible) {
            startPage = Math.max(0, endPage - maxVisible + 1);
        }

        const pages = [];
        for (let i = startPage; i <= endPage; i++) {
            pages.push(i);
        }
        return pages;
    };

    const goToPage = (page: number) => {
        if (page >= 0 && page < totalPages) {
            setCurrentPage(page);
        }
    };

    const nextPage = () => {
        if (currentPage < totalPages - 1) {
            goToPage(currentPage + 1);
        }
    };

    const prevPage = () => {
        if (currentPage > 0) {
            goToPage(currentPage - 1);
        }
    };

    const firstPage = () => {
        goToPage(0);
    };

    const lastPage = () => {
        goToPage(totalPages - 1);
    };

    const handleRowsPerPageChange = (newRowsPerPage: number) => {
        const startItem = startIndex;
        setRowsPerPage(newRowsPerPage);
        const newCurrentPage = Math.floor(startItem / newRowsPerPage);
        setCurrentPage(Math.min(newCurrentPage, Math.ceil(totalRecords / newRowsPerPage) - 1));
    };

    return (
        <div className="paginator">
            <div className="rows-per-page">
                <span>Afficher</span>
                <select
                    value={rowsPerPage}
                    onChange={(e) => handleRowsPerPageChange(parseInt(e.target.value))}
                >
                    {rowsPerPageOptions.map((option) => (
                        <option key={option} value={option}>
                            {option}
                        </option>
                    ))}
                </select>
                <span>lignes</span>
            </div>

            <div className="page-controls">
                <button
                    className="page-btn"
                    onClick={firstPage}
                    disabled={currentPage === 0}
                >
                    «
                </button>
                <button
                    className="page-btn"
                    onClick={prevPage}
                    disabled={currentPage === 0}
                >
                    ‹
                </button>
                <div className="page-numbers">
                    {renderPageNumbers().map((page) => (
                        <button
                            key={page}
                            className={`page-btn ${page === currentPage ? 'active' : ''}`}
                            onClick={() => goToPage(page)}
                        >
                            {page + 1}
                        </button>
                    ))}
                </div>
                <button
                    className="page-btn"
                    onClick={nextPage}
                    disabled={currentPage === totalPages - 1}
                >
                    ›
                </button>
                <button
                    className="page-btn"
                    onClick={lastPage}
                    disabled={currentPage === totalPages - 1}
                >
                    »
                </button>
            </div>

            <div className="info">
                Affichage {startIndex + 1}-{endIndex} sur {totalRecords}
            </div>
        </div>
    );
}
