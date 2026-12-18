package se.trainlookup.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import se.trainlookup.app.ui.DetailScreen
import se.trainlookup.app.ui.MainScreen
import se.trainlookup.app.ui.theme.TrainTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            TrainTheme {
                AppNav()
            }
        }
    }
}

@Composable
private fun AppNav() {
    val nav = rememberNavController()
    NavHost(navController = nav, startDestination = "main") {
        composable("main") {
            MainScreen(onOpen = { dep ->
                nav.navigate("detail/${dep.trafficDate}/${dep.trainNumber}")
            })
        }
        composable("detail/{trafficDate}/{trainNumber}") { entry ->
            val date = entry.arguments?.getString("trafficDate").orEmpty()
            val train = entry.arguments?.getString("trainNumber").orEmpty()
            DetailScreen(trafficDate = date, trainNumber = train, onBack = { nav.popBackStack() })
        }
    }
}
