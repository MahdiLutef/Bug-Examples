CREATE FUNCTION get_all_salaries()
RETURNS TABLE(employee_id INT, salary NUMERIC)
SECURITY DEFINER
AS $$
    SELECT employee_id, salary FROM employee_salaries;
$$ LANGUAGE sql;

GRANT EXECUTE ON FUNCTION get_all_salaries() TO app_readonly_role;
