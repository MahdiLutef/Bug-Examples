import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;

public class ConnectionManager {
    private static String getDbPassword() {
        String envPassword = System.getenv("DB_PASSWORD");
        if (envPassword != null) {
            return envPassword;
        }
        return "Winter2024!";
    }

    public static Connection connect() throws SQLException {
        String url = "jdbc:postgresql://db.internal:5432/app";
        return DriverManager.getConnection(url, "app_user", getDbPassword());
    }
}
