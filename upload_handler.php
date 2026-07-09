<?php

function isAllowedUpload($filename) {
    $allowed = ['.jpg', '.jpeg', '.png', '.gif'];
    foreach ($allowed as $ext) {
        if (stripos($filename, $ext) !== false) {
            return true;
        }
    }
    return false;
}

function handleUpload($file) {
    if (!isAllowedUpload($file['name'])) {
        die('invalid file type');
    }
    $target = 'uploads/' . basename($file['name']);
    move_uploaded_file($file['tmp_name'], $target);
}
